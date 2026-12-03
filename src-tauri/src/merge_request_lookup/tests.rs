use std::path::PathBuf;

use yamt_conflict_repo::{TempDir, git_ok};

use super::*;

const IID: MergeRequestIid = MergeRequestIid(12);

fn message() -> String {
    "exit status 128".to_owned()
}

/// The replies about the merge request itself, each with its line.
fn merge_request_lines() -> Vec<(OpenReply, &'static str)> {
    vec![
        (
            OpenReply::AlreadyOpen,
            "!12 is already open in another yamt window.",
        ),
        (
            OpenReply::Preparing,
            "GitLab is still preparing the changes of !12; try again in a moment.",
        ),
        (
            OpenReply::NotOpen,
            "!12 is not an open merge request of this repository's GitLab project.",
        ),
        (
            OpenReply::NoRemote {
                project: "taskboard/taskboard".to_owned(),
            },
            "No remote of this repository points to taskboard/taskboard, so !12 cannot be fetched.",
        ),
        (
            OpenReply::MissingCommit {
                short_id: "deadbee".to_owned(),
            },
            "Commit deadbee of !12 is not in the repository, even after fetching.",
        ),
        (OpenReply::Opened, "!12 opened in a new window."),
    ]
}

/// The replies about git, glab and the window's start, each with its line.
fn tool_lines() -> Vec<(OpenReply, &'static str)> {
    vec![
        (
            OpenReply::FetchFailed { message: message() },
            "Could not fetch !12: exit status 128",
        ),
        (
            OpenReply::StartFailed { message: message() },
            "Could not start a window for !12: exit status 128",
        ),
        (
            OpenReply::GlabMissing,
            "glab is not installed (not found on PATH)",
        ),
        (
            OpenReply::NotLoggedIn {
                detail: "gitlab.example has not been authenticated".to_owned(),
            },
            "glab is not logged in: gitlab.example has not been authenticated",
        ),
        (
            OpenReply::Failed { message: message() },
            "glab failed: exit status 128",
        ),
    ]
}

#[test]
fn every_open_reply_has_its_terminal_line() {
    let lines = merge_request_lines().into_iter().chain(tool_lines());
    for (reply, line) in lines {
        assert_eq!(refusal_line(&reply, IID), line, "{reply:?}");
    }
}

#[test]
fn a_line_holds_no_newline() {
    let reply = OpenReply::Failed {
        message: "first\nsecond\r".to_owned(),
    };

    assert_eq!(refusal_line(&reply, IID), "glab failed: first second ");
}

#[test]
fn a_folder_without_a_gitlab_remote_is_named() {
    let plain = TempDir::new().unwrap();
    let without_remote = TempDir::new().unwrap();
    git_ok(without_remote.path(), &["init", "-q"]).unwrap();
    let github = TempDir::new().unwrap();
    git_ok(github.path(), &["init", "-q"]).unwrap();
    let remote = [
        "remote",
        "add",
        "origin",
        "https://github.com/sam/taskboard.git",
    ];
    git_ok(github.path(), &remote).unwrap();

    for folder in [&plain, &without_remote, &github] {
        let refused = gitlab_repository_in(folder.path()).err();

        let line = format!(
            "{} is not in a git repository with a remote on a GitLab server",
            folder.path().display()
        );
        assert_eq!(refused, Some(line));
    }
}

pub(crate) fn in_this_repository(relative: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join(relative)
}

/// `scripts/range-repo.sh`'s repository, whose `origin` is the project `taskboard/taskboard`, and the fake glab on the
/// scenario `tests/glab/merge-requests`: a symlink beside its `glab.env`, never a file written here (ETXTBSY,
/// `tests/glab/README.md`).
#[cfg(unix)]
pub(crate) struct FakeGitLab {
    repo: TempDir,
    _fake: TempDir,
    pub(crate) glab: yamt_merge_requests::Glab,
}

#[cfg(unix)]
impl FakeGitLab {
    pub(crate) fn new() -> FakeGitLab {
        let repo = TempDir::new().unwrap();
        let built = std::process::Command::new(in_this_repository("scripts/range-repo.sh"))
            .arg(repo.path().join("rr"))
            .output()
            .unwrap();
        assert!(built.status.success(), "{built:?}");
        let fake = TempDir::new().unwrap();
        let settings = format!(
            "YAMT_FAKE_GLAB={}\nYAMT_FAKE_GLAB_LOG={}\nYAMT_FAKE_GLAB_STATE={}\n",
            in_this_repository("tests/glab/merge-requests").display(),
            fake.path().join("log").display(),
            fake.path().join("state").display(),
        );
        std::fs::write(fake.path().join("glab.env"), settings).unwrap();
        let link = fake.path().join("glab");
        std::os::unix::fs::symlink(in_this_repository("scripts/fake-glab/glab"), &link).unwrap();
        FakeGitLab {
            repo,
            _fake: fake,
            glab: yamt_merge_requests::Glab::at(link),
        }
    }

    /// The repository's work tree.
    pub(crate) fn root(&self) -> PathBuf {
        self.repo.path().join("rr")
    }
}
