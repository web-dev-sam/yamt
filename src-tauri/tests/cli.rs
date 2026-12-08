#![cfg(test)]

use std::fs;
use std::process::{Command, Output};

use yamt_conflict_repo::{TempDir, git_ok};

fn yamt(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_yamt"))
        .args(args)
        .env_remove("YAMT_LOG")
        .env_remove("YAMT_LAUNCHER")
        .output()
        .unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn help_prints_usage_and_exits_zero() {
    let output = yamt(&["--help"]);
    assert_eq!(output.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&output.stdout).starts_with("usage: yamt [--repo <path>]"));
}

#[test]
fn version_prints_the_workspace_version() {
    let output = yamt(&["--version"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        format!("yamt {}\n", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn usage_errors_exit_two_with_usage_on_stderr() {
    for args in [&["--repo"][..], &["--bogus"]] {
        let output = yamt(args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(
            stderr(&output).contains("usage: yamt"),
            "{}",
            stderr(&output)
        );
    }
}

#[test]
fn the_ai_flag_exits_two_as_unknown() {
    let output = yamt(&["--ai"]);
    assert_eq!(output.status.code(), Some(2));
    let stderr = stderr(&output);
    assert!(
        stderr.starts_with("yamt: unknown argument --ai\n"),
        "{stderr}"
    );
    assert!(stderr.contains("usage: yamt"), "{stderr}");
    assert!(stderr.contains("       yamt --last-project\n"), "{stderr}");
}

#[test]
fn repository_without_conflicts_exits_zero_with_nothing_to_merge() {
    let dir = TempDir::new().unwrap();
    git_ok(dir.path(), &["init", "--quiet"]).unwrap();
    let output = yamt(&["--repo", dir.path().to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(0));
    let stderr = stderr(&output);
    let Some(named) = stderr
        .strip_prefix("yamt: nothing to merge in ")
        .and_then(|rest| rest.strip_suffix('\n'))
    else {
        panic!("{stderr}");
    };
    assert_eq!(
        fs::canonicalize(named).unwrap(),
        fs::canonicalize(dir.path()).unwrap()
    );
}

#[test]
fn plain_directory_exits_two_with_the_git_error() {
    let dir = TempDir::new().unwrap();
    let output = yamt(&["--repo", dir.path().to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(2));
    let stderr = stderr(&output);
    assert!(stderr.starts_with("yamt: "), "{stderr}");
    assert!(stderr.contains("not a git repository"), "{stderr}");
}

#[cfg(target_os = "linux")]
mod unreviewed {
    use std::path::{Path, PathBuf};
    use std::process::{Command, Output};

    use yamt_conflict_repo::TempDir;
    use yamt_range::{PairLock, RangeSpec, Resolved};
    use yamt_reviewed::{ReviewOf, ReviewedStore};

    /// !12's changes in `scripts/range-repo.sh`'s repository: the merge base to `feature`.
    const MERGE_REQUEST_12: &str =
        "531ea52dfb892e20206010fb6cd6161d9c88964a..9c1ba3fc606a3776061d23006b83e2af2a357112";
    const MARKED: [&str; 2] = ["src/board/board.ts", "docs/keys.md"];
    /// What `--unreviewed` prints for !12 with `MARKED` marked.
    const UNMARKED_LINES: &str = concat!(
        "config\n",
        "data/big.txt\n",
        "docs/current.md\n",
        "docs/legacy.txt\n",
        "public/logo.png\n",
        "src/api/mockBoards.ts\n",
        "src/board/reminders.ts\n",
        "tools/build.sh\n",
        "tools/deploy.sh\n",
        "tools/setup.cmd\n",
        "vendor/ui\n",
    );

    fn in_this_repository(relative: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join(relative)
    }

    /// `scripts/range-repo.sh`'s repository and a home of its own; glab on PATH is the fake on
    /// `tests/glab/merge-requests`.
    struct Setup {
        repo: TempDir,
        home: TempDir,
    }

    impl Setup {
        fn new() -> Setup {
            let repo = TempDir::new().unwrap();
            let built = Command::new(in_this_repository("scripts/range-repo.sh"))
                .arg(repo.path().join("rr"))
                .output()
                .unwrap();
            assert!(built.status.success(), "{built:?}");
            Setup {
                repo,
                home: TempDir::new().unwrap(),
            }
        }

        fn root(&self) -> PathBuf {
            self.repo.path().join("rr")
        }

        fn data_dir(&self) -> PathBuf {
            self.home.path().join("data")
        }

        fn resolved(&self) -> Resolved {
            let spec = RangeSpec::parse(MERGE_REQUEST_12).unwrap();
            Resolved::resolve(&self.root(), &spec).unwrap()
        }

        /// Marks `MARKED` Reviewed in !12's changes, as its window keeps them.
        fn mark(&self) {
            let range = self.resolved().list().unwrap();
            let review = ReviewOf::MergeRequest {
                project: "taskboard/taskboard".to_owned(),
                iid: 12,
            };
            let reviewed_dir = self.data_dir().join("yamt").join("reviewed");
            let mut store = ReviewedStore::open(&reviewed_dir, review, &range).unwrap();
            for entry in range.entries() {
                if MARKED.contains(&entry.path.as_str()) {
                    store.mark(&range, entry.id).unwrap();
                }
            }
        }

        fn yamt(&self, args: &[&str]) -> Output {
            self.command(args).env_remove("YAMT_LOG").output().unwrap()
        }

        fn command(&self, args: &[&str]) -> Command {
            let inherited = std::env::var_os("PATH").unwrap_or_default();
            let mut folders = vec![in_this_repository("scripts/fake-glab")];
            folders.extend(std::env::split_paths(&inherited));
            let mut command = Command::new(env!("CARGO_BIN_EXE_yamt"));
            command
                .args(args)
                .arg("--repo")
                .arg(self.root())
                .env("HOME", self.home.path())
                .env("XDG_DATA_HOME", self.data_dir())
                .env("PATH", std::env::join_paths(folders).unwrap())
                .env(
                    "YAMT_FAKE_GLAB",
                    in_this_repository("tests/glab/merge-requests"),
                )
                .env_remove("YAMT_FAKE_GLAB_LOG")
                .env_remove("YAMT_FAKE_GLAB_STATE")
                .env("NO_COLOR", "1");
            command
        }
    }

    #[test]
    fn unreviewed_logs_when_yamt_log_asks() {
        let setup = Setup::new();

        let output = setup
            .command(&["--mr=12", "--unreviewed"])
            .env("YAMT_LOG", "info")
            .output()
            .unwrap();

        assert_eq!(output.status.code(), Some(0), "{output:?}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains(" INFO "), "{stderr}");
    }

    #[test]
    fn unreviewed_prints_the_files_not_marked_reviewed_one_per_line() {
        let setup = Setup::new();
        setup.mark();

        for args in [["--diff=!12", "--unreviewed"], ["--mr=12", "--unreviewed"]] {
            let output = setup.yamt(&args);

            assert_eq!(output.status.code(), Some(0), "{output:?}");
            assert_eq!(String::from_utf8_lossy(&output.stderr), "");
            assert_eq!(
                String::from_utf8_lossy(&output.stdout),
                UNMARKED_LINES,
                "{args:?}"
            );
        }
    }

    #[test]
    fn unreviewed_prints_the_same_while_a_window_shows_the_merge_request() {
        let setup = Setup::new();
        setup.mark();
        let range_dir = setup.data_dir().join("yamt").join("range");
        let _window = PairLock::take(&range_dir, &setup.resolved()).unwrap();

        let output = setup.yamt(&["--mr=12", "--unreviewed"]);

        assert_eq!(output.status.code(), Some(0), "{output:?}");
        assert_eq!(String::from_utf8_lossy(&output.stdout), UNMARKED_LINES);
    }

    #[test]
    fn unreviewed_of_an_unknown_merge_request_is_one_stderr_line_and_exit_two() {
        let setup = Setup::new();

        let output = setup.yamt(&["--diff=!99", "--unreviewed"]);

        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty(), "{output:?}");
        assert_eq!(
            String::from_utf8_lossy(&output.stderr),
            "yamt: !99 is not an open merge request of this repository's GitLab project.\n"
        );
    }

    #[test]
    fn unreviewed_without_a_merge_request_is_a_usage_error() {
        let setup = Setup::new();

        let output = setup.yamt(&["--diff=a..b", "--unreviewed"]);

        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty(), "{output:?}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        let refusal = "yamt: --unreviewed goes with --diff=!<iid> or --mr=<iid>\nusage: yamt";
        assert!(stderr.starts_with(refusal), "{stderr}");
    }
}
