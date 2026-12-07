//! Git subprocess layer: reads and writes index stages and blobs as bytes, reads what git is doing
//! (`Repo::stop`), the merge heads, the refs that point at them, the merge message, the paths rerere still
//! tracks and the merge driver config, re-runs git's merge of one file, aborts or continues the operation,
//! lists the files that changed between two commits, and makes and reads a shared clone (`checkout.rs`);
//! fetches a merge request's commits without writing a ref, or its branches into their remote-tracking branches
//! (`fetch.rs`); creates, checks out, moves and deletes a branch and starts a merge (`branch.rs`); pushes a branch
//! (`push.rs`); lists a remote's refs (`ls_remote.rs`), finds which commits the object store lacks (`objects.rs`) and
//! merges two commits without a worktree, answering clean or the stages left conflicted (`merge_tree.rs`); runs
//! glab, GitLab's command line, the same way, and reads the HTTP answer `glab api --include` prints (`glab/http.rs`).
#![forbid(unsafe_code)]

mod abort_continue;
mod attributes;
mod blob;
mod branch;
mod checkout;
mod diff;
mod entry;
mod fetch;
mod glab;
mod ls_remote;
mod merge_config;
mod merge_file;
mod merge_tree;
mod names;
mod objects;
mod operation;
mod program;
mod push;
mod repo;
mod rerere;
mod run;
mod sequence;
mod todo;
mod version;

pub use abort_continue::GitRun;
pub use attributes::{AttributeValue, MergeAttributes};
pub use blob::BlobReader;
pub use checkout::StatusEntry;
pub use diff::{Changed, ChangedFile, Numstat, TreeSide};
pub use entry::{Oid, Stage, StageEntry};
pub use fetch::FETCH_TIMEOUT;
pub use glab::{
    AuthStatus, GLAB_TIMEOUT, Glab, GlabRun, HttpAnswer, HttpCall, TIMED_OUT, first_line,
    http_call, last_line,
};
pub use ls_remote::RemoteRef;
pub use merge_config::MergeConfig;
pub use merge_file::{MergeFileOptions, OURS_LABEL, THEIRS_LABEL};
pub use merge_tree::{MergeOutcome, merge_tree_supported};
pub use names::{CommitSummary, RemoteUrl};
pub use operation::{Operation, Progress, Rebase, Stop, StopId};
pub use push::PUSH_TIMEOUT;
pub use repo::Repo;
pub use version::GitVersion;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("git executable not found on PATH")]
    GitNotFound,
    #[error("`{}` failed with {}: {stderr}", args.join(" "), exit_description(*status))]
    GitFailed {
        args: Vec<String>,
        status: Option<i32>,
        stderr: String,
    },
    #[error("`{}` timed out after {after:?}", args.join(" "))]
    Timeout {
        args: Vec<String>,
        after: std::time::Duration,
    },
    #[error("blob {} missing from the object database", oid.as_str())]
    BlobMissing { oid: Oid },
    #[error("unexpected output from git {command}: {output}")]
    UnexpectedOutput {
        command: &'static str,
        output: String,
    },
    #[error("cannot read {}: {source}", path.display())]
    ReadFailed {
        path: std::path::PathBuf,
        source: std::io::Error,
    },
    #[error("cannot write {}: {source}", path.display())]
    WriteFailed {
        path: std::path::PathBuf,
        source: std::io::Error,
    },
    #[error("i/o error while running git: {0}")]
    Io(#[from] std::io::Error),
    #[error("i/o error while running {}: {source}", program.display())]
    GlabIo {
        program: std::path::PathBuf,
        source: std::io::Error,
    },
    #[error(
        "{} is a partial clone: a shared clone of it cannot check out the files it never fetched",
        root.display()
    )]
    PartialClone { root: std::path::PathBuf },
}

pub type Result<T, E = Error> = std::result::Result<T, E>;

fn exit_description(status: Option<i32>) -> String {
    match status {
        Some(code) => format!("exit status {code}"),
        None => "killed by signal".to_owned(),
    }
}
