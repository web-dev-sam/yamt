mod merges;

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::time::Duration;

use yamt_gitio::{FETCH_TIMEOUT, GitVersion, Oid, Repo, merge_tree_supported};

use crate::open::{branch_ref, head_ref};
use crate::page::count;
use crate::readiness::{GitLabMerge, Merged};
use crate::remote::remote_for;
use crate::{CheckedRow, GitLabRepository, MergeRequestIid, NotCountedReason};
use merges::{MERGE_PHASE_LIMIT, merge_and_send, merged};

/// 18× the 1.1 s measured on gitlab.com (`docs/slices/briefs/local-conflicts-design.md` §2.2 "Numbers").
const REMOTE_REFS_TIMEOUT: Duration = Duration::from_secs(20);
const HEAD_REFS: &str = "refs/merge-requests/*/head";

/// One row of a load as the check needs it.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct RowToCheck {
    pub iid: MergeRequestIid,
    pub target_branch: String,
    /// GitLab's `diffHeadSha`; `None` when GitLab sent none, or no commit id.
    pub head: Option<Oid>,
    pub gitlab: GitLabMerge,
}

/// The rows one load sent, as the check needs them (project path; per row its iid, target branch, `diffHeadSha`
/// and GitLab's merge status); made only by `list_merge_requests`.
pub struct ConflictCheck {
    pub(crate) full_path: String,
    pub(crate) rows: Vec<RowToCheck>,
}

/// The merges this app's run has done: (target commit, source commit) → outcome, a conflict's count with it. Held
/// by the shell for the run and lent to each check (architecture §3.9 as amended, plan #149); never cleared.
#[derive(Debug, Default)]
pub struct MergedPairs {
    outcomes: HashMap<Pair, Merged>,
}

/// The two commits merged for a row: its target branch's tip and GitLab's head of the merge request.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Pair {
    target: Oid,
    source: Oid,
}

/// A row whose two commits the remote advertises as GitLab names them.
type PairedRow<'a> = (&'a RowToCheck, Pair);

/// What one load's check did: its one log line and what the tests read. Every row is counted once in
/// `remembered`, `moving`, `kept`, or (the rest) decided by a merge run now.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CheckSummary {
    /// Rows in the check.
    pub rows: u32,
    /// `merge-tree` runs started.
    pub merges: u32,
    /// Refspecs in the one fetch; 0 without a fetch.
    pub fetched_refs: u32,
    /// Rows decided from `MergedPairs`.
    pub remembered: u32,
    /// Rows whose `refs/merge-requests/<iid>/head` is not GitLab's `diffHeadSha` (request rule 5).
    pub moving: u32,
    /// Other rows keeping GitLab's answer: no head, a ref not advertised, a failed, timed-out or unstarted merge, a
    /// stopped check.
    pub kept: u32,
    /// The first thing that went wrong (git too old, no remote, ls-remote, fetch, a merge).
    pub problem: Option<String>,
}

/// One check's account of its rows: the summary's counts, why each row left the check without a local merge, and
/// the rows a local merge decided (remembered or run now).
#[derive(Debug, Default)]
struct Tally {
    summary: CheckSummary,
    left: HashMap<MergeRequestIid, NotCountedReason>,
    decided: HashSet<MergeRequestIid>,
}

/// What stopped the check, or failed one pair's merge: the rows' reason and the message the summary logs.
#[derive(Debug, PartialEq, Eq)]
struct Failed {
    why: NotCountedReason,
    problem: String,
}

impl fmt::Display for CheckSummary {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{} rows: {} merges, {} refs fetched, {} remembered, {} moving, {} kept",
            self.rows, self.merges, self.fetched_refs, self.remembered, self.moving, self.kept
        )?;
        match &self.problem {
            Some(problem) => write!(formatter, "; {problem}"),
            None => Ok(()),
        }
    }
}

/// Request rules 4–8 for one load: GitLab's commits only, one `ls-remote`, at most one fetch, merges two at a
/// time; each row whose readiness changes goes to `on_checked` as soon as its pair is decided, and when the check
/// ends each GitLab conflict it could not merge, with why (on the calling thread). Writes no ref, no `FETCH_HEAD`,
/// no index, no working tree; logs one line.
pub fn check_conflicts(
    repository: &GitLabRepository,
    check: &ConflictCheck,
    memory: &mut MergedPairs,
    on_checked: &dyn Fn(CheckedRow),
) -> CheckSummary {
    let mut tally = Tally::default();
    let stop = match check_rows(repository, check, memory, on_checked, &mut tally) {
        Ok(()) => None,
        Err(failed) => {
            tally.summary.problem = Some(failed.problem);
            Some(failed.why)
        }
    };
    for row in uncounted_rows(&check.rows, &tally.decided, &tally.left, stop) {
        on_checked(row);
    }
    let mut summary = tally.summary;
    summary.rows = count(check.rows.len());
    summary.kept = summary.rows - summary.moving - count(tally.decided.len());
    if summary.problem.is_some() {
        tracing::warn!(%summary, "local conflict check");
    } else {
        tracing::info!(%summary, "local conflict check");
    }
    summary
}

/// Design §2.2 steps 1–8; `Err` is what stopped the check.
fn check_rows(
    repository: &GitLabRepository,
    check: &ConflictCheck,
    memory: &mut MergedPairs,
    on_checked: &dyn Fn(CheckedRow),
    tally: &mut Tally,
) -> Result<(), Failed> {
    leave_without_commits(&check.rows, tally);
    if check.rows.iter().all(|row| row.head.is_none()) {
        return Ok(());
    }
    let repo = repository.repo();
    let version = repo.version().map_err(|error| Failed {
        why: NotCountedReason::GitFailed,
        problem: error.to_string(),
    })?;
    require_merge_tree(version)?;
    let remote =
        remote_for(repository.gitlab_remotes(), &check.full_path).ok_or_else(|| Failed {
            why: NotCountedReason::NoRemote,
            problem: format!(
                "no remote of the repository names the project {}",
                check.full_path
            ),
        })?;
    let advertised = advertised_refs(repo, &remote.name, &check.rows)?;
    let paired = paired_rows(&check.rows, &advertised, tally);
    let not_remembered = send_remembered(paired, memory, on_checked, tally);
    let to_merge = fetched_unless_local(repo, &remote.name, not_remembered, tally)?;
    let merge = |pair: &Pair| merged(repo, pair);
    merge_and_send(
        &to_merge,
        &merge,
        MERGE_PHASE_LIMIT,
        memory,
        on_checked,
        tally,
    );
    Ok(())
}

/// Before any git runs: each row without a head, or whose target holds `:`, leaves the check with
/// `CommitsUnknown`.
fn leave_without_commits(rows: &[RowToCheck], tally: &mut Tally) {
    for row in rows {
        if row.head.is_none() || branch_ref(&row.target_branch).is_err() {
            tally.left.insert(row.iid, NotCountedReason::CommitsUnknown);
        }
    }
}

/// One `ls-remote` of `remote_ref_patterns`: each advertised ref's name and commit.
fn advertised_refs(
    repo: &Repo,
    remote: &str,
    rows: &[RowToCheck],
) -> Result<HashMap<Vec<u8>, Oid>, Failed> {
    let patterns = remote_ref_patterns(rows);
    let patterns: Vec<&str> = patterns.iter().map(String::as_str).collect();
    let advertised = repo
        .remote_refs(remote, &patterns, REMOTE_REFS_TIMEOUT)
        .map_err(|message| Failed {
            why: NotCountedReason::RemoteUnreachable,
            problem: format!("ls-remote: {message}"),
        })?;
    Ok(advertised
        .into_iter()
        .map(|found| (found.name, found.id))
        .collect())
}

fn require_merge_tree(version: GitVersion) -> Result<(), Failed> {
    if merge_tree_supported(version) {
        Ok(())
    } else {
        Err(Failed {
            why: NotCountedReason::GitTooOld,
            problem: format!(
                "git {}.{} cannot merge without a checkout (needs 2.38)",
                version.major, version.minor
            ),
        })
    }
}

/// `refs/heads/<t>` once for each target of a row with a head, a target holding `:` left out, then every merge
/// request's head ref.
fn remote_ref_patterns(rows: &[RowToCheck]) -> Vec<String> {
    let mut patterns = Vec::new();
    for row in rows.iter().filter(|row| row.head.is_some()) {
        if let Ok(pattern) = branch_ref(&row.target_branch)
            && !patterns.contains(&pattern)
        {
            patterns.push(pattern);
        }
    }
    patterns.push(HEAD_REFS.to_owned());
    patterns
}

/// Each row with a head whose target tip and head ref the remote advertises, and whose head ref is GitLab's head;
/// a row whose head ref is another commit is counted `moving` (request rule 5). A row without a head or with a
/// target holding `:` left before git ran.
fn paired_rows<'a>(
    rows: &'a [RowToCheck],
    advertised: &HashMap<Vec<u8>, Oid>,
    tally: &mut Tally,
) -> Vec<PairedRow<'a>> {
    let mut paired = Vec::new();
    for row in rows {
        let Some(head) = &row.head else { continue };
        let Ok(target_ref) = branch_ref(&row.target_branch) else {
            continue;
        };
        let target = advertised.get(target_ref.as_bytes());
        let head_ref = advertised.get(head_ref(row.iid).as_bytes());
        let (Some(target), Some(head_ref)) = (target, head_ref) else {
            tally.left.insert(row.iid, NotCountedReason::CommitsUnknown);
            continue;
        };
        if head_ref != head {
            tally.summary.moving += 1;
            tally.left.insert(row.iid, NotCountedReason::HeadMoved);
            continue;
        }
        let pair = Pair {
            target: target.clone(),
            source: head.clone(),
        };
        paired.push((row, pair));
    }
    paired
}

/// Sends each row whose pair `memory` holds, when its readiness changes; the others come back.
fn send_remembered<'a>(
    paired: Vec<PairedRow<'a>>,
    memory: &MergedPairs,
    on_checked: &dyn Fn(CheckedRow),
    tally: &mut Tally,
) -> Vec<PairedRow<'a>> {
    let mut not_remembered = Vec::new();
    for (row, pair) in paired {
        match memory.outcomes.get(&pair) {
            Some(merged) => {
                tally.summary.remembered += 1;
                tally.decided.insert(row.iid);
                send_if_changed(row, merged, on_checked);
            }
            None => not_remembered.push((row, pair)),
        }
    }
    not_remembered
}

/// The rows whose commits are all local after at most one fetch of the missing ones; a failed fetch drops only
/// the rows that needed it. `Err` when git cannot tell which commits are local.
fn fetched_unless_local<'a>(
    repo: &Repo,
    remote: &str,
    rows: Vec<PairedRow<'a>>,
    tally: &mut Tally,
) -> Result<Vec<PairedRow<'a>>, Failed> {
    if rows.is_empty() {
        return Ok(rows);
    }
    let mut ids = Vec::new();
    for (_, pair) in &rows {
        ids.extend([pair.target.clone(), pair.source.clone()]);
    }
    let missing = repo.missing_commits(&ids).map_err(|error| Failed {
        why: NotCountedReason::GitFailed,
        problem: error.to_string(),
    })?;
    let missing: HashSet<Oid> = missing.into_iter().collect();
    if missing.is_empty() {
        return Ok(rows);
    }
    let refspecs = refspecs_for(&rows, &missing);
    tally.summary.fetched_refs = count(refspecs.len());
    let refspecs: Vec<&str> = refspecs.iter().map(String::as_str).collect();
    let Err(message) = repo.fetch_without_refs(remote, &refspecs, FETCH_TIMEOUT) else {
        return Ok(rows);
    };
    tally.summary.problem = Some(format!("fetch: {message}"));
    Ok(with_local_commits(rows, &missing, tally))
}

/// The rows neither of whose commits is `missing`; the others leave the check, their fetch failed.
fn with_local_commits<'a>(
    rows: Vec<PairedRow<'a>>,
    missing: &HashSet<Oid>,
    tally: &mut Tally,
) -> Vec<PairedRow<'a>> {
    let mut local = Vec::new();
    for (row, pair) in rows {
        if missing.contains(&pair.target) || missing.contains(&pair.source) {
            tally.left.insert(row.iid, NotCountedReason::FetchFailed);
        } else {
            local.push((row, pair));
        }
    }
    local
}

/// `refs/heads/<t>` for each missing target tip and `refs/merge-requests/<iid>/head` for each missing head, once.
fn refspecs_for(rows: &[PairedRow], missing: &HashSet<Oid>) -> Vec<String> {
    let mut refspecs = Vec::new();
    for (row, pair) in rows {
        let needed = [
            (&pair.target, branch_ref(&row.target_branch)),
            (&pair.source, Ok(head_ref(row.iid))),
        ];
        for (id, refspec) in needed {
            if let Ok(refspec) = refspec
                && missing.contains(id)
                && !refspecs.contains(&refspec)
            {
                refspecs.push(refspec);
            }
        }
    }
    refspecs
}

fn send_if_changed(row: &RowToCheck, merged: &Merged, on_checked: &dyn Fn(CheckedRow)) {
    let readiness = row.gitlab.readiness_after(merged);
    if readiness != row.gitlab.readiness() {
        on_checked(CheckedRow {
            iid: row.iid,
            readiness,
        });
    }
}

/// The reasons' sweep (design §2.2, request rule 3): each row GitLab calls conflicting that no local merge
/// decided, with why it has no count: the reason recorded where it left the check, else `stop`, the reason the
/// check stopped.
fn uncounted_rows(
    rows: &[RowToCheck],
    decided: &HashSet<MergeRequestIid>,
    left: &HashMap<MergeRequestIid, NotCountedReason>,
    stop: Option<NotCountedReason>,
) -> Vec<CheckedRow> {
    let mut uncounted = Vec::new();
    for row in rows.iter().filter(|row| !decided.contains(&row.iid)) {
        let Some(why) = left.get(&row.iid).copied().or(stop) else {
            continue;
        };
        if let Some(readiness) = row.gitlab.uncounted(why) {
            uncounted.push(CheckedRow {
                iid: row.iid,
                readiness,
            });
        }
    }
    uncounted
}

#[cfg(test)]
mod tests;
