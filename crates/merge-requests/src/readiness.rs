use crate::{BlockedReason, ConflictCount, NotCountedReason, Readiness};

/// What yamt's own merge of a row's two commits found: clean, or conflicts with their count.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Merged {
    Clean,
    Conflicts { count: ConflictCount },
}

/// What GitLab says of a merge request's merge, read once per row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GitLabMerge {
    status: MergeStatus,
    conflicts: bool,
    draft: bool,
}

/// GitLab's `DetailedMergeStatus` (GraphQL reference) in five.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum MergeStatus {
    Mergeable,
    Conflict,
    NeedsRebase,
    /// GitLab has not decided yet: `CHECKING`, `UNCHECKED`, `PREPARING`, `APPROVALS_SYNCING`, or no status.
    Unchecked,
    Blocked(BlockedReason),
}

impl GitLabMerge {
    /// A row's merge status, `conflicts` flag and draft flag as GitLab sent them; an unknown status blocks, in
    /// GitLab's word, with a warning.
    pub(crate) fn read(status: Option<&str>, conflicts: bool, draft: bool) -> GitLabMerge {
        GitLabMerge {
            status: status.map_or(MergeStatus::Unchecked, merge_status),
            conflicts,
            draft,
        }
    }

    /// GitLab's answer alone: its merge status, unless the merge request conflicts (its `conflicts` flag or a
    /// `CONFLICT` status). A conflict comes first, with what else blocks the merge (request rule 2, #1998), and is
    /// not counted until the local check reports.
    pub(crate) fn readiness(&self) -> Readiness {
        let checking = ConflictCount::NotCounted {
            why: NotCountedReason::Checking,
        };
        if self.conflicts {
            return self.conflicting(checking);
        }
        match &self.status {
            MergeStatus::Mergeable => Readiness::Ready,
            MergeStatus::Conflict => self.conflicting(checking),
            MergeStatus::NeedsRebase => Readiness::NeedsRebase,
            MergeStatus::Unchecked => Readiness::Checking,
            MergeStatus::Blocked(reason) => Readiness::Blocked {
                reason: reason.clone(),
            },
        }
    }

    /// The readiness once yamt merged GitLab's two commits itself (request rules 2 and 3): its own merge decides
    /// the conflict and carries its count, GitLab's `conflicts` flag is not read, and GitLab's status keeps the other
    /// blockers. A clean merge GitLab calls conflicting or has not checked is `MergesCleanly`, never `Ready`.
    pub(crate) fn readiness_after(&self, merged: &Merged) -> Readiness {
        match merged {
            Merged::Conflicts { count } => self.conflicting(count.clone()),
            Merged::Clean => match &self.status {
                MergeStatus::Mergeable => Readiness::Ready,
                MergeStatus::Conflict | MergeStatus::Unchecked => Readiness::MergesCleanly,
                MergeStatus::NeedsRebase => Readiness::NeedsRebase,
                MergeStatus::Blocked(reason) => Readiness::Blocked {
                    reason: reason.clone(),
                },
            },
        }
    }

    /// GitLab's own conflict with `why` in place of `Checking`; `None` when GitLab's answer is no conflict.
    pub(crate) fn uncounted(&self, why: NotCountedReason) -> Option<Readiness> {
        if let Readiness::Conflicts { also, .. } = self.readiness() {
            let count = ConflictCount::NotCounted { why };
            Some(Readiness::Conflicts { also, count })
        } else {
            None
        }
    }

    /// A conflict with the status's blocked reason, then `Draft` for a draft: GitLab never merges one, whatever its
    /// status says.
    fn conflicting(&self, count: ConflictCount) -> Readiness {
        let mut also = match &self.status {
            MergeStatus::Blocked(reason) => vec![reason.clone()],
            MergeStatus::Mergeable
            | MergeStatus::Conflict
            | MergeStatus::NeedsRebase
            | MergeStatus::Unchecked => Vec::new(),
        };
        if self.draft && !also.contains(&BlockedReason::Draft) {
            also.push(BlockedReason::Draft);
        }
        Readiness::Conflicts { also, count }
    }
}

fn merge_status(status: &str) -> MergeStatus {
    match status {
        "MERGEABLE" => MergeStatus::Mergeable,
        "CONFLICT" => MergeStatus::Conflict,
        "NEED_REBASE" => MergeStatus::NeedsRebase,
        "CHECKING" | "UNCHECKED" | "PREPARING" | "APPROVALS_SYNCING" => MergeStatus::Unchecked,
        blocking => MergeStatus::Blocked(blocked_reason(blocking)),
    }
}

fn blocked_reason(status: &str) -> BlockedReason {
    match status {
        "DRAFT_STATUS" => BlockedReason::Draft,
        "DISCUSSIONS_NOT_RESOLVED" => BlockedReason::Discussions,
        "NOT_APPROVED" => BlockedReason::Approvals,
        "CI_MUST_PASS" => BlockedReason::PipelineMustPass,
        "CI_STILL_RUNNING" => BlockedReason::PipelineRunning,
        "REQUESTED_CHANGES" => BlockedReason::ChangesRequested,
        "BLOCKED_STATUS" => BlockedReason::Dependencies,
        "EXTERNAL_STATUS_CHECKS" => BlockedReason::StatusChecks,
        "JIRA_ASSOCIATION" => BlockedReason::JiraIssue,
        "LOCKED_LFS_FILES" => BlockedReason::LockedFiles,
        "LOCKED_PATHS" => BlockedReason::LockedPaths,
        "MERGE_TIME" => BlockedReason::MergeTime,
        "NOT_OPEN" => BlockedReason::NotOpen,
        "COMMITS_STATUS" => BlockedReason::SourceBranch,
        "SECURITY_POLICIES_VIOLATIONS" => BlockedReason::SecurityPolicies,
        "SECURITY_POLICY_PIPELINE_CHECK" => BlockedReason::SecurityPipelines,
        "TITLE_NOT_MATCHING" => BlockedReason::TitleRule,
        unknown => {
            tracing::warn!(status = unknown, "unknown merge status, shown as blocked");
            BlockedReason::Other {
                status: unknown.to_owned(),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use BlockedReason::{Discussions, Draft};
    use yamt_merge_core::LineCounts;

    fn merge(status: MergeStatus, conflicts: bool, draft: bool) -> GitLabMerge {
        GitLabMerge {
            status,
            conflicts,
            draft,
        }
    }

    fn counted() -> ConflictCount {
        ConflictCount::Counted {
            lines: LineCounts {
                added: 1,
                deleted: 2,
                conflicting: 3,
            },
            paths: vec!["a.txt".to_owned()],
            more_paths: 0,
            not_text: 0,
        }
    }

    fn not_counted(why: NotCountedReason) -> ConflictCount {
        ConflictCount::NotCounted { why }
    }

    fn conflicts(also: &[BlockedReason], count: ConflictCount) -> Readiness {
        Readiness::Conflicts {
            also: also.to_vec(),
            count,
        }
    }

    fn blocked(reason: BlockedReason) -> Readiness {
        Readiness::Blocked { reason }
    }

    fn local_conflict() -> Merged {
        Merged::Conflicts { count: counted() }
    }

    /// Design §2.1's table: each status, then what else a conflict names and what a local clean merge gives, for a
    /// row that is not a draft.
    fn after_table() -> [(MergeStatus, Vec<BlockedReason>, Readiness); 5] {
        [
            (MergeStatus::Mergeable, vec![], Readiness::Ready),
            (MergeStatus::Conflict, vec![], Readiness::MergesCleanly),
            (MergeStatus::NeedsRebase, vec![], Readiness::NeedsRebase),
            (MergeStatus::Unchecked, vec![], Readiness::MergesCleanly),
            (
                MergeStatus::Blocked(Discussions),
                vec![Discussions],
                blocked(Discussions),
            ),
        ]
    }

    #[test]
    fn the_local_merge_decides_the_conflict_with_its_count_and_gitlab_s_status_the_rest_whatever_its_conflicts_flag()
     {
        for (status, also, on_clean) in after_table() {
            for flag in [false, true] {
                let merge = merge(status.clone(), flag, false);
                let on_conflicts = conflicts(&also, counted());
                assert_eq!(
                    merge.readiness_after(&local_conflict()),
                    on_conflicts,
                    "{merge:?}"
                );
                assert_eq!(merge.readiness_after(&Merged::Clean), on_clean, "{merge:?}");
            }
        }
    }

    #[test]
    fn a_draft_s_local_conflict_ends_in_draft_once_and_a_clean_draft_keeps_gitlab_s_answer() {
        let statuses = [
            (MergeStatus::Mergeable, vec![Draft], Readiness::Ready),
            (MergeStatus::Conflict, vec![Draft], Readiness::MergesCleanly),
            (
                MergeStatus::NeedsRebase,
                vec![Draft],
                Readiness::NeedsRebase,
            ),
            (
                MergeStatus::Unchecked,
                vec![Draft],
                Readiness::MergesCleanly,
            ),
            (
                MergeStatus::Blocked(Discussions),
                vec![Discussions, Draft],
                blocked(Discussions),
            ),
            (MergeStatus::Blocked(Draft), vec![Draft], blocked(Draft)),
        ];
        for (status, also, on_clean) in statuses {
            for flag in [false, true] {
                let merge = merge(status.clone(), flag, true);
                let on_conflicts = conflicts(&also, counted());
                assert_eq!(
                    merge.readiness_after(&local_conflict()),
                    on_conflicts,
                    "{merge:?}"
                );
                assert_eq!(merge.readiness_after(&Merged::Clean), on_clean, "{merge:?}");
            }
        }
    }

    #[test]
    fn gitlab_s_conflict_waits_for_the_check_and_only_it_is_uncounted_with_the_reason_in_its_place()
    {
        let why = NotCountedReason::HeadMoved;
        for (status, also, _) in after_table() {
            let flagged = merge(status.clone(), true, false);
            let checking = conflicts(&also, not_counted(NotCountedReason::Checking));
            assert_eq!(flagged.readiness(), checking, "{flagged:?}");
            let uncounted = Some(conflicts(&also, not_counted(why)));
            assert_eq!(flagged.uncounted(why), uncounted, "{flagged:?}");

            let unflagged = merge(status.clone(), false, false);
            let gitlab_conflict = status == MergeStatus::Conflict;
            let expected = gitlab_conflict.then(|| conflicts(&also, not_counted(why)));
            assert_eq!(unflagged.uncounted(why), expected, "{unflagged:?}");
        }
        let draft = merge(MergeStatus::Blocked(Discussions), true, true);
        let both = conflicts(&[Discussions, Draft], not_counted(why));
        assert_eq!(draft.uncounted(why), Some(both));
    }

    #[test]
    fn a_missing_status_is_unchecked_and_an_unknown_one_blocks_in_gitlab_s_word() {
        assert_eq!(
            GitLabMerge::read(None, false, true).status,
            MergeStatus::Unchecked
        );
        let unknown = GitLabMerge::read(Some("MERGE_TRAIN_STUCK"), true, false);
        let other = BlockedReason::Other {
            status: "MERGE_TRAIN_STUCK".to_owned(),
        };
        assert_eq!(unknown, merge(MergeStatus::Blocked(other), true, false));
    }
}
