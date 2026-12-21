use serde::Serialize;
use specta::Type;
use yamt_merge_core::LineCounts;

use crate::{Label, MergeRequestIid, Person, Reviewer, WebPage};

/// A pipeline's status, GitLab's fifteen folded into the seven the window shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum CiStatus {
    /// It succeeded.
    Passed,
    /// It failed.
    Failed,
    /// It runs.
    Running,
    /// It waits to run.
    Pending,
    /// It was canceled.
    Canceled,
    /// It was skipped.
    Skipped,
    /// It waits for a manual job.
    Manual,
}

/// A failed job of a merge request's latest pipeline, the latest run of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FailedJob {
    /// The job's name.
    pub name: String,
    /// Its stage's name.
    pub stage: String,
    /// Whether the pipeline may pass while it fails.
    pub allow_failure: bool,
    /// Its log page; `None` when GitLab is not on https or sent an odd path.
    pub page: Option<WebPage>,
}

/// A merge request's latest pipeline.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Pipeline {
    /// Its status.
    pub status: CiStatus,
    /// Its failed jobs, in GitLab's order.
    pub failed_jobs: Vec<FailedJob>,
    /// Whether it has more failed jobs than were asked for.
    pub more_failed_jobs: bool,
}

/// How much a merge request changes, GitLab's counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ChangeSize {
    /// Lines added.
    pub additions: u32,
    /// Lines removed.
    pub deletions: u32,
    /// Files changed.
    pub files: u32,
}

/// Whether a merge request can be merged, GitLab's `detailedMergeStatus` folded with its `conflicts` flag, or with
/// yamt's own merge of its two commits: one state per row, a conflict first.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Readiness {
    /// It can be merged.
    Ready,
    /// Its branch conflicts with its target.
    Conflicts {
        /// What else blocks it, GitLab's status first, then `Draft`; empty when nothing else is known.
        also: Vec<BlockedReason>,
        /// Its lines as the merge window Resolve opens would show them, or why yamt could not count them.
        count: ConflictCount,
    },
    /// Its branch must be rebased first.
    NeedsRebase,
    /// GitLab still checks whether it can be merged.
    Checking,
    /// Something other than a conflict blocks it.
    Blocked {
        /// What blocks it.
        reason: BlockedReason,
    },
    /// yamt's own merge of GitLab's two commits is clean, and GitLab's status says nothing of the other blockers:
    /// it still checks, or keeps a conflict that hides them (request rule 3).
    MergesCleanly,
}

/// A conflicting row's lines, from yamt's own merge of GitLab's two commits (request part C).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ConflictCount {
    /// yamt merged and counted it.
    #[serde(rename_all = "camelCase")]
    Counted {
        /// Summed over the conflicted files (`yamt_merge_core::line_counts`), saturating.
        lines: LineCounts,
        /// The first `SHOWN_PATHS` (5) conflicted paths, git's order, lossy UTF-8.
        paths: Vec<String>,
        /// Conflicted paths beyond `paths`.
        more_paths: u32,
        /// Conflicted files whose lines were not counted: the merge window cannot show them as text.
        not_text: u32,
    },
    /// yamt has no count.
    NotCounted {
        /// Why.
        why: NotCountedReason,
    },
}

/// Why a conflicting row has no count (design §2.2's table); the window words it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum NotCountedReason {
    /// GitLab's answer, before the local check reports.
    Checking,
    /// git is older than 2.38.
    GitTooOld,
    /// No remote of the checkout is the GitLab project.
    NoRemote,
    /// The remote could not be reached.
    RemoteUnreachable,
    /// GitLab or the remote does not name its latest commit.
    CommitsUnknown,
    /// Its branch changed since GitLab last looked.
    HeadMoved,
    /// Its commits could not be fetched.
    FetchFailed,
    /// git could not merge or read it.
    GitFailed,
    /// Merging and counting took too long.
    TooSlow,
}

/// A row the local check changed, or a GitLab conflict it could not count, with why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CheckedRow {
    /// The row's merge request.
    pub iid: MergeRequestIid,
    /// Its readiness by the local merge, or GitLab's conflict with why it has no count.
    pub readiness: Readiness,
}

/// What blocks a merge, GitLab's `DetailedMergeStatus` in the window's words.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum BlockedReason {
    /// It is a draft.
    Draft,
    /// Discussions are unresolved.
    Discussions,
    /// Approvals are missing.
    Approvals,
    /// The pipeline must pass.
    PipelineMustPass,
    /// The pipeline still runs.
    PipelineRunning,
    /// A reviewer requested changes.
    ChangesRequested,
    /// Merge requests it depends on must be merged first.
    Dependencies,
    /// External status checks must pass.
    StatusChecks,
    /// Its title or description must name a Jira issue.
    JiraIssue,
    /// It changes LFS files someone locked.
    LockedFiles,
    /// It changes paths someone locked.
    LockedPaths,
    /// It may not be merged at this time.
    MergeTime,
    /// It is not open.
    NotOpen,
    /// Its source branch is missing or has no commits.
    SourceBranch,
    /// Security policies are not satisfied.
    SecurityPolicies,
    /// Security policy pipelines must pass.
    SecurityPipelines,
    /// Its title does not match the project's rule.
    TitleRule,
    /// A status yamt does not know.
    Other {
        /// GitLab's word for it.
        status: String,
    },
}

/// One open merge request as a row of the list.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
#[expect(
    clippy::struct_excessive_bools,
    reason = "four independent facts GitLab sends about a row; no two of them make one state"
)]
pub struct MergeRequestRow {
    /// Its number.
    pub iid: MergeRequestIid,
    /// Its title, GitLab's "Draft: " prefix included.
    pub title: String,
    /// GitLab's description holds more than white space.
    pub has_description: bool,
    /// GitLab's ISO 8601 time, as sent.
    pub created_at: String,
    /// Whether it is a draft.
    pub draft: bool,
    /// Who opened it; `None` when GitLab names no one.
    pub author: Option<Person>,
    /// Its assignees.
    pub assignees: Vec<Person>,
    /// Its reviewers and how far each review is.
    pub reviewers: Vec<Reviewer>,
    /// Its labels, in GitLab's order.
    pub labels: Vec<Label>,
    /// Resolvable discussions not yet resolved.
    pub open_discussions: u32,
    /// Who approved it.
    pub approved_by: Vec<Person>,
    /// GitLab's `updateMergeRequest` permission for you: whether you may re-request a review and add or remove
    /// assignees and reviewers.
    pub may_rerequest: bool,
    /// Its latest pipeline; `None` when it has none.
    pub pipeline: Option<Pipeline>,
    /// Its page on GitLab; `None` when GitLab is not on https.
    pub page: Option<WebPage>,
    /// How much it changes; `None` when GitLab has not computed its diff.
    pub size: Option<ChangeSize>,
    /// Whether it can be merged.
    pub readiness: Readiness,
    /// Its source branch's name as GitLab sends it, a fork's included.
    pub source_branch: String,
    /// Whether its branch lives in another project than its target, or in a deleted one.
    pub from_fork: bool,
}

/// One page of the list, sent as soon as it arrives.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MergeRequestPage {
    /// The logged-in user's username.
    pub me: Option<String>,
    /// The page's merge requests, newest first.
    pub rows: Vec<MergeRequestRow>,
}
