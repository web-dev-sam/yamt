#![cfg(test)]
#![cfg(unix)]

#[expect(dead_code, reason = "these tests use part of the shared helpers")]
mod fake_glab;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc;

use yamt_conflict_repo::{TempDir, git_ok};
use yamt_local_merge::MergeRequestBranches;
use yamt_merge_core::{LineCounts, line_counts};
use yamt_merge_requests::{
    BlockedReason, CheckSummary, CheckedRow, ConflictCount, GitLabRepository, ListEnd,
    MergeRequestIid, MergedPairs, NotCountedReason, Readiness, check_conflicts, gitlab_repository,
    list_merge_requests,
};
use yamt_session::MergeSession;

use fake_glab::{Fake, in_this_repository};

const BARE: &str = ".git/fake-gitlab.git";
const FEATURE_CLEAN: &str = "refs/heads/feature/clean";

/// `scripts/local-conflicts-repo.sh`'s repository with the fake glab on the `local-conflicts/` scenario.
struct Setup {
    repo: TempDir,
    fake: Fake,
}

impl Setup {
    fn new() -> Setup {
        let repo = tempfile::tempdir().unwrap();
        let built = Command::new(in_this_repository("scripts/local-conflicts-repo.sh"))
            .arg(repo.path().join("lc"))
            .output()
            .unwrap();
        assert!(built.status.success(), "{built:?}");
        Setup {
            repo,
            fake: Fake::new("local-conflicts"),
        }
    }

    fn root(&self) -> PathBuf {
        self.repo.path().join("lc")
    }

    fn repository(&self) -> GitLabRepository {
        gitlab_repository(&self.root()).unwrap()
    }

    /// One load: the list, then the check with `memory`; the rows the check sent, by iid, and its summary.
    fn load(&self, memory: &mut MergedPairs) -> (Vec<CheckedRow>, CheckSummary) {
        self.load_with(memory, || {})
    }

    /// As `load`, with `between` run after the list and before the check.
    fn load_with(
        &self,
        memory: &mut MergedPairs,
        between: impl FnOnce(),
    ) -> (Vec<CheckedRow>, CheckSummary) {
        let repository = self.repository();
        let listed = list_merge_requests(&repository, Some(&self.fake.glab), &|_| {});
        assert_eq!(listed.end, ListEnd::Loaded);
        between();
        let (sender, sent) = mpsc::channel();
        let on_checked = |row| sender.send(row).unwrap();
        let summary = check_conflicts(&repository, &listed.to_check.unwrap(), memory, &on_checked);
        let mut rows: Vec<CheckedRow> = sent.try_iter().collect();
        rows.sort_by_key(|row| row.iid);
        (rows, summary)
    }

    /// What the check must leave as it was: every ref, the status, HEAD's bytes and whether `FETCH_HEAD` exists.
    fn untouched(&self) -> (Vec<u8>, Vec<u8>, Vec<u8>, bool) {
        let root = self.root();
        (
            git_ok(&root, &["for-each-ref"]).unwrap(),
            git_ok(&root, &["status", "--porcelain"]).unwrap(),
            fs::read(root.join(".git/HEAD")).unwrap(),
            root.join(".git/FETCH_HEAD").exists(),
        )
    }

    /// Points the fake GitLab's `refs/merge-requests/<iid>/head` at `target`.
    fn move_head_ref(&self, iid: u32, target: &str) {
        let bare = format!("--git-dir={}", self.root().join(BARE).display());
        let head_ref = format!("refs/merge-requests/{iid}/head");
        git_ok(&self.root(), &[&bare, "update-ref", &head_ref, target]).unwrap();
    }

    /// Deletes the object of the commit the fake GitLab's `refs/merge-requests/<iid>/head` names; the ref stays.
    fn remove_head_commit(&self, iid: u32) {
        let bare = self.root().join(BARE);
        let git_dir = format!("--git-dir={}", bare.display());
        let head_ref = format!("refs/merge-requests/{iid}/head");
        let id = git_ok(&self.root(), &[&git_dir, "rev-parse", &head_ref]).unwrap();
        let id = String::from_utf8(id).unwrap();
        let (directory, file) = id.trim().split_at(2);
        fs::remove_file(bare.join("objects").join(directory).join(file)).unwrap();
    }
}

fn checked(iid: u32, readiness: Readiness) -> CheckedRow {
    CheckedRow {
        iid: MergeRequestIid(iid),
        readiness,
    }
}

fn conflicts(also: &[BlockedReason], count: ConflictCount) -> Readiness {
    Readiness::Conflicts {
        also: also.to_vec(),
        count,
    }
}

fn not_counted(why: NotCountedReason) -> ConflictCount {
    ConflictCount::NotCounted { why }
}

fn counted(lines: [u32; 3], paths: &[&str], more_paths: u32, not_text: u32) -> ConflictCount {
    let [added, deleted, conflicting] = lines;
    ConflictCount::Counted {
        lines: LineCounts {
            added,
            deleted,
            conflicting,
        },
        paths: paths.iter().map(|path| (*path).to_owned()).collect(),
        more_paths,
        not_text,
    }
}

/// !40's count (`tests/glab/README.md`): nine conflicted files, `assets/logo.bin` binary.
fn many_files() -> ConflictCount {
    let paths = [
        "assets/logo.bin",
        "src/board/card.ts",
        "src/many/f1.ts",
        "src/many/f2.ts",
        "src/many/f3.ts",
    ];
    counted([1, 1, 16], &paths, 4, 1)
}

/// !42's and !47's count: `card.ts` alone.
fn due_dates() -> ConflictCount {
    counted([0, 0, 4], &["src/board/card.ts"], 0, 0)
}

/// The scenario table's "sent after the check" column (`tests/glab/README.md`), by iid, with !44 moving.
fn table_rows() -> Vec<CheckedRow> {
    use BlockedReason::{Discussions, Draft};
    vec![
        checked(40, conflicts(&[], many_files())),
        checked(41, Readiness::MergesCleanly),
        checked(42, conflicts(&[], due_dates())),
        checked(43, Readiness::MergesCleanly),
        checked(44, conflicts(&[], not_counted(NotCountedReason::HeadMoved))),
        checked(45, Readiness::MergesCleanly),
        checked(47, conflicts(&[Discussions, Draft], due_dates())),
        checked(48, Readiness::MergesCleanly),
        checked(
            49,
            conflicts(&[], not_counted(NotCountedReason::CommitsUnknown)),
        ),
    ]
}

/// `rows` with the row of `iid` replaced by `readiness`.
fn with_row(rows: Vec<CheckedRow>, iid: u32, readiness: &Readiness) -> Vec<CheckedRow> {
    let replaced = rows.into_iter().map(|row| {
        if row.iid == MergeRequestIid(iid) {
            checked(iid, readiness.clone())
        } else {
            row
        }
    });
    replaced.collect()
}

#[test]
fn the_local_merge_decides_conflicts_and_gitlab_the_rest() {
    let setup = Setup::new();

    let (rows, summary) = setup.load(&mut MergedPairs::default());

    assert_eq!(rows, table_rows());
    let expected = CheckSummary {
        rows: 10,
        merges: 6,
        fetched_refs: 3,
        remembered: 0,
        moving: 1,
        kept: 1,
        problem: None,
    };
    assert_eq!(summary, expected);
    let argv = setup.fake.logged("argv: ");
    let calls = "the list's three glab calls, none of the check's";
    assert_eq!(argv.len(), 3, "{calls}: {argv:?}");
}

#[test]
fn a_head_ref_ahead_of_gitlabs_head_is_not_counted_until_it_is_gitlabs_head() {
    let setup = Setup::new();
    let mut memory = MergedPairs::default();

    let (rows, summary) = setup.load(&mut memory);

    assert_eq!(rows, table_rows());
    assert_eq!(summary.moving, 1);

    setup.move_head_ref(44, FEATURE_CLEAN);
    let (rows, summary) = setup.load(&mut memory);

    let merged = with_row(table_rows(), 44, &Readiness::MergesCleanly);
    assert_eq!(rows, merged);
    assert_eq!((summary.moving, summary.remembered), (0, 9));
}

#[test]
fn a_second_load_with_the_same_pairs_merges_and_fetches_nothing() {
    let setup = Setup::new();
    let mut memory = MergedPairs::default();
    let (first, _) = setup.load(&mut memory);

    let (rows, summary) = setup.load(&mut memory);

    assert_eq!(rows, first);
    assert_eq!(rows, table_rows());
    let expected = CheckSummary {
        rows: 10,
        merges: 0,
        fetched_refs: 0,
        remembered: 8,
        moving: 1,
        kept: 1,
        problem: None,
    };
    assert_eq!(summary, expected);
}

#[test]
fn the_check_leaves_refs_status_head_and_fetch_head_byte_identical() {
    let setup = Setup::new();
    let before = setup.untouched();
    let mut memory = MergedPairs::default();

    setup.load(&mut memory);
    setup.load(&mut memory);

    assert_eq!(setup.untouched(), before);
    assert!(!before.3, "FETCH_HEAD before the first load");
}

/// Each GitLab conflict the check sends as `why` when it stops before merging, !49's `CommitsUnknown` kept.
fn stopped_rows(why: NotCountedReason) -> [CheckedRow; 4] {
    let stopped = conflicts(&[], not_counted(why));
    [
        checked(40, stopped.clone()),
        checked(41, stopped.clone()),
        checked(44, stopped),
        checked(
            49,
            conflicts(&[], not_counted(NotCountedReason::CommitsUnknown)),
        ),
    ]
}

#[test]
fn an_unreachable_remote_keeps_every_gitlab_answer_and_sends_each_gitlab_conflict_with_why() {
    let setup = Setup::new();
    let bare = setup.root().join(BARE);
    let move_bare_away = || fs::rename(&bare, setup.root().join(".git/moved.git")).unwrap();

    let (rows, summary) = setup.load_with(&mut MergedPairs::default(), move_bare_away);

    assert_eq!(rows, stopped_rows(NotCountedReason::RemoteUnreachable));
    assert_eq!((summary.merges, summary.kept), (0, 10));
    let problem = summary.problem.unwrap();
    let ls_remote_line = format!(
        "ls-remote: fatal: '{}' does not appear to be a git repository",
        bare.display()
    );
    assert_eq!(problem, ls_remote_line);
}

#[test]
fn a_failed_fetch_keeps_only_the_rows_that_needed_it() {
    let setup = Setup::new();
    let lose_the_fork_commit = || setup.remove_head_commit(45);

    let (rows, summary) = setup.load_with(&mut MergedPairs::default(), lose_the_fork_commit);

    let fetch_failed = conflicts(&[], not_counted(NotCountedReason::FetchFailed));
    let expected: Vec<CheckedRow> = with_row(table_rows(), 40, &fetch_failed)
        .into_iter()
        .filter(|row| row.iid != MergeRequestIid(45))
        .collect();
    assert_eq!(rows, expected);
    assert_eq!((summary.merges, summary.kept), (4, 3));
    let problem = summary.problem.unwrap();
    assert!(problem.starts_with("fetch: "), "{problem}");
}

#[test]
fn a_checkout_without_the_projects_remote_sends_each_gitlab_conflict_as_no_remote() {
    let setup = Setup::new();
    let other_project = "https://gitlab.example/taskboard/other.git";
    git_ok(
        &setup.root(),
        &["remote", "set-url", "origin", other_project],
    )
    .unwrap();

    let (rows, summary) = setup.load(&mut MergedPairs::default());

    assert_eq!(rows, stopped_rows(NotCountedReason::NoRemote));
    assert_eq!((summary.merges, summary.kept), (0, 10));
    let problem = "no remote of the repository names the project taskboard/taskboard";
    assert_eq!(summary.problem.as_deref(), Some(problem));
}

#[test]
fn a_checkout_moved_away_before_the_check_sends_each_gitlab_conflict_as_git_failed() {
    let setup = Setup::new();
    let move_checkout_away = || fs::rename(setup.root(), setup.repo.path().join("moved")).unwrap();

    let (rows, summary) = setup.load_with(&mut MergedPairs::default(), move_checkout_away);

    assert_eq!(rows, stopped_rows(NotCountedReason::GitFailed));
    assert_eq!((summary.merges, summary.kept), (0, 10));
    let spawn_failed = "i/o error while running git: No such file or directory (os error 2)";
    assert_eq!(summary.problem.as_deref(), Some(spawn_failed));
}

#[test]
fn git_failing_to_tell_which_commits_are_local_sends_each_paired_gitlab_conflict_as_git_failed() {
    let setup = Setup::new();
    // `cat-file` reads git's core config and dies on a bad `core.compression`; `ls-remote` does not read it
    // (git-config(1) "core.compression", git 2.56).
    let break_cat_file = || {
        let config = ["config", "core.compression", "not-a-level"];
        git_ok(&setup.root(), &config).unwrap();
    };

    let (rows, summary) = setup.load_with(&mut MergedPairs::default(), break_cat_file);

    let head_moved = conflicts(&[], not_counted(NotCountedReason::HeadMoved));
    let stopped = stopped_rows(NotCountedReason::GitFailed);
    assert_eq!(rows, with_row(stopped.to_vec(), 44, &head_moved));
    let counts = (summary.merges, summary.fetched_refs, summary.moving);
    assert_eq!(counts, (0, 0, 1));
    let problem = summary.problem.unwrap();
    assert!(problem.contains("cat-file"), "{problem}");
}

/// What the merge window Resolve opens shows for merge request `iid`, `branch` into `target`, in a fresh copy of the
/// scenario: its lines summed over each text file's chunks, its paths, and its files that are not text.
fn window_count(iid: u32, branch: &str, target: &str) -> (LineCounts, Vec<String>, u32) {
    let setup = Setup::new();
    let branches = MergeRequestBranches {
        iid,
        remote: "origin".to_owned(),
        branch: branch.to_owned(),
        target: target.to_owned(),
    };
    let started = yamt_local_merge::start(&setup.root(), &branches).unwrap();
    assert!(started.conflicts, "{started:?}");
    window_lines(&setup.root())
}

fn window_lines(root: &Path) -> (LineCounts, Vec<String>, u32) {
    let mut session = MergeSession::open(root).unwrap();
    let mut lines = LineCounts::default();
    let mut not_text = 0;
    let files = session.files();
    for file in &files {
        if file.unsupported.is_some() {
            not_text += 1;
            continue;
        }
        let loaded = session.load(&file.path).unwrap();
        let chunks: Vec<_> = loaded.chunks.into_iter().map(|merge| merge.chunk).collect();
        lines = lines.saturating_add(line_counts(&chunks));
    }
    let paths = files.into_iter().map(|file| file.path).collect();
    (lines, paths, not_text)
}

/// The check's count for `iid` in its first load of a fresh copy of the scenario.
fn check_count(rows: &[CheckedRow], iid: u32) -> ConflictCount {
    let row = rows
        .iter()
        .find(|row| row.iid == MergeRequestIid(iid))
        .unwrap();
    let Readiness::Conflicts { count, .. } = &row.readiness else {
        panic!("{row:?}");
    };
    count.clone()
}

/// RK80's detector: Resolve itself (`yamt_local_merge::start`), then the merge window's own session, count the same
/// lines, files and paths as the check.
#[test]
fn the_counts_are_those_of_the_window_resolve_opens() {
    let (rows, _) = Setup::new().load(&mut MergedPairs::default());
    let resolved = [
        (40, "feature/many", "release/many"),
        (42, "feature/due-dates", "main"),
    ];
    for (iid, branch, target) in resolved {
        let (lines, paths, not_text) = window_count(iid, branch, target);

        let shown = paths.iter().take(5).map(String::as_str);
        let more_paths = u32::try_from(paths.len().saturating_sub(5)).unwrap();
        let window = counted(
            [lines.added, lines.deleted, lines.conflicting],
            &shown.collect::<Vec<_>>(),
            more_paths,
            not_text,
        );
        assert_eq!(check_count(&rows, iid), window, "!{iid}");
    }
}
