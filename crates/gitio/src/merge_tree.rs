use std::time::Duration;

use crate::entry::{Oid, StageEntry, parse_unmerged};
use crate::objects::refuse_lazy_fetch;
use crate::repo::Repo;
use crate::run::{Access, argv, failure, finished_within};
use crate::{Error, GitVersion, Result};

const MERGE_TREE: &str = "merge-tree";
const NO_GLOBAL_ATTRIBUTES: &str = "core.attributesFile=";
const CONFLICTS_STATUS: i32 = 1;
const FIRST_WITH_WRITE_TREE: GitVersion = GitVersion {
    major: 2,
    minor: 38,
};

/// Whether `version` has `merge-tree --write-tree` (git 2.38.0 release notes).
#[must_use]
pub fn merge_tree_supported(version: GitVersion) -> bool {
    version >= FIRST_WITH_WRITE_TREE
}

/// git's merge of two commits: clean, or its conflicted stages as `git merge` would leave them in the index.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MergeOutcome {
    Clean,
    /// Every conflicted stage in git's order (by path), `first`'s side as stage 2; empty for a conflict no file
    /// shows (a directory rename, git-merge-tree(1) "MISTAKES TO AVOID").
    Conflicts {
        stages: Vec<StageEntry>,
    },
}

impl Repo {
    /// `git merge-tree --write-tree -z --no-messages <first> <second>`: exit 0 → `Clean`, exit 1 with nothing on
    /// stderr → `Conflicts` with the stages it lists, any other exit → `Error::GitFailed`; killed at `timeout` →
    /// `Error::Timeout`. Leaves the merge's objects unreferenced in the object store; never reads or writes the
    /// index, the working tree or a ref (git-merge-tree(1)), and never fetches an object a partial clone lacks: the
    /// run fails instead. No `--quiet`: git 2.50.1 exited 0 on a content conflict the plain form reports (brief
    /// local-conflicts-no-quiet). Attributes come from `first`'s tree only (`attr.tree`), never the working tree,
    /// the global or the system file (gitattributes(5); git(1) "ENVIRONMENT" `GIT_ATTR_NOSYSTEM`); except
    /// `$GIT_DIR/info/attributes`, which gitattributes(5) reads with the highest precedence, and git before 2.43,
    /// which ignores `attr.tree` (git 2.43.0 release notes).
    pub fn merge_tree(&self, first: &Oid, second: &Oid, timeout: Duration) -> Result<MergeOutcome> {
        let attributes_tree = format!("attr.tree={}", first.as_str());
        let args = [
            "-c",
            &attributes_tree,
            "-c",
            NO_GLOBAL_ATTRIBUTES,
            MERGE_TREE,
            "--write-tree",
            "-z",
            "--no-messages",
            first.as_str(),
            second.as_str(),
        ];
        let mut command = self.command(Access::Write, &args);
        refuse_lazy_fetch(&mut command);
        command.env("GIT_ATTR_NOSYSTEM", "1");
        let args = argv(&command);
        let finished = finished_within(command, &args, None, timeout)?;
        if finished.status.success() {
            return Ok(MergeOutcome::Clean);
        }
        // git also exits 1 for a commit it cannot find, printing "merge-tree: <id> - not something we can merge"
        // (measured with git 2.56); a conflict leaves stderr empty.
        if finished.status.code() == Some(CONFLICTS_STATUS)
            && finished.stderr.trim_ascii().is_empty()
        {
            let stages = conflicted_stages(&finished.stdout)?;
            return Ok(MergeOutcome::Conflicts { stages });
        }
        Err(failure(args, &finished))
    }
}

// git v2.38.0 builtin/merge-tree.c `real_merge`: with `-z` and `--no-messages`, the tree id NUL, then one
// `ls-files -u -z` record per conflicted stage, and nothing else.
fn conflicted_stages(output: &[u8]) -> Result<Vec<StageEntry>> {
    let mut parts = output.splitn(2, |&byte| byte == b'\0');
    let tree = parts.next().unwrap_or_default();
    let stages = parts.next().ok_or_else(|| Error::UnexpectedOutput {
        command: MERGE_TREE,
        output: String::from_utf8_lossy(output).into_owned(),
    })?;
    Oid::parse(&String::from_utf8_lossy(tree))?;
    parse_unmerged(stages, MERGE_TREE)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn supported(major: u32, minor: u32) -> bool {
        merge_tree_supported(GitVersion { major, minor })
    }

    #[test]
    fn git_before_2_38_cannot_merge_without_a_worktree() {
        assert!(!supported(2, 37));
        assert!(!supported(1, 99));
    }

    #[test]
    fn git_2_38_and_later_can_merge_without_a_worktree() {
        assert!(supported(2, 38));
        assert!(supported(3, 0));
    }

    const TREE: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";
    const BLOB: &str = "0123456789abcdef0123456789abcdef01234567";

    use std::path::Path;

    use crate::entry::Stage;

    #[test]
    fn the_tree_id_then_each_stage_record_parse_into_the_stages() {
        let output = format!("{TREE}\0100644 {BLOB} 2\ta b.txt\0120000 {BLOB} 3\ta b.txt\0");

        let stages = conflicted_stages(output.as_bytes()).unwrap();

        let modes: Vec<(u32, Stage)> = stages
            .iter()
            .map(|entry| (entry.mode, entry.stage))
            .collect();
        assert_eq!(
            modes,
            [(0o100_644, Stage::Ours), (0o120_000, Stage::Theirs)]
        );
        assert!(
            stages
                .iter()
                .all(|entry| entry.path == Path::new("a b.txt"))
        );
        assert_eq!(
            conflicted_stages(format!("{TREE}\0").as_bytes()).unwrap(),
            []
        );
    }

    #[test]
    fn output_without_a_tree_id_and_its_nul_or_with_a_message_is_unexpected() {
        let message = format!("{TREE}\0Auto-merging a.txt\0");
        for output in [TREE.to_owned(), "tree\0".to_owned(), message] {
            let parsed = conflicted_stages(output.as_bytes());

            assert!(
                matches!(parsed, Err(Error::UnexpectedOutput { .. })),
                "{output:?}: {parsed:?}"
            );
        }
    }
}
