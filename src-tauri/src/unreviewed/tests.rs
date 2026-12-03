use yamt_conflict_repo::TempDir;

use super::*;

const IID: MergeRequestIid = MergeRequestIid(12);

#[cfg(unix)]
mod on_the_fake_gitlab {
    use std::collections::BTreeMap;
    use std::path::PathBuf;

    use yamt_range::{PairLock, Range, RangeSpec, Resolved};
    use yamt_reviewed::ReviewedStore;

    use super::*;
    use crate::fake_gitlab::{FakeGitLab, MERGE_REQUEST_12};
    use crate::range::range_folder;
    use crate::window::app_folder;

    /// A range holding `config`, `docs/current.md`, `docs/legacy.txt`, `tools/*` and `vendor/ui` as `feature`'s first
    /// commit left them, before !12's last commit (9c1ba3f) changes them.
    const BEFORE_THE_LAST_COMMIT: &str = "5f9d381d2306ae5110df08ef1fa0d0cbd04edb3b..feature~1";
    const PROJECT: &str = "taskboard/taskboard";

    /// The fake GitLab and a data folder of its own.
    struct Setup {
        gitlab: FakeGitLab,
        data: TempDir,
    }

    impl Setup {
        fn new() -> Setup {
            Setup {
                gitlab: FakeGitLab::new(),
                data: TempDir::new().unwrap(),
            }
        }

        fn reviewed_dir(&self) -> PathBuf {
            reviewed_folder(&app_folder(self.data.path()))
        }

        fn resolved(&self, spec: &str) -> Resolved {
            Resolved::resolve(&self.gitlab.root(), &RangeSpec::parse(spec).unwrap()).unwrap()
        }

        fn range(&self, spec: &str) -> Range {
            self.resolved(spec).list().unwrap()
        }

        /// Marks Reviewed, with !12's review, each file of the range `spec` whose path `is_marked` keeps.
        fn mark(&self, spec: &str, is_marked: impl Fn(&str) -> bool) {
            let range = self.range(spec);
            let review = ReviewOf::MergeRequest {
                project: PROJECT.to_owned(),
                iid: IID.0,
            };
            let mut store = ReviewedStore::open(&self.reviewed_dir(), review, &range).unwrap();
            for entry in range.entries() {
                if is_marked(&entry.path) {
                    store.mark(&range, entry.id).unwrap();
                }
            }
        }

        fn listed(&self, iid: MergeRequestIid) -> Result<Vec<String>, String> {
            unreviewed(
                &self.gitlab.root(),
                Some(&self.gitlab.glab),
                iid,
                &self.reviewed_dir(),
            )
        }

        fn all_paths(&self) -> Vec<String> {
            let range = self.range(MERGE_REQUEST_12);
            range
                .entries()
                .iter()
                .map(|entry| entry.path.clone())
                .collect()
        }
    }

    /// Every file under `folder` with its bytes, by path.
    fn files_under(folder: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
        let mut files = BTreeMap::new();
        let Ok(entries) = std::fs::read_dir(folder) else {
            return files;
        };
        for entry in entries {
            let path = entry.unwrap().path();
            if path.is_dir() {
                files.extend(files_under(&path));
            } else {
                let bytes = std::fs::read(&path).unwrap();
                files.insert(path, bytes);
            }
        }
        files
    }

    #[test]
    fn the_merge_request_s_files_not_marked_reviewed_are_listed_in_list_order() {
        let setup = Setup::new();
        let all = setup.all_paths();
        let marked = [all[1].clone(), all[3].clone()];
        setup.mark(MERGE_REQUEST_12, |path| {
            marked.iter().any(|kept| kept == path)
        });

        let listed = setup.listed(IID);

        let others: Vec<String> = all
            .into_iter()
            .filter(|path| !marked.contains(path))
            .collect();
        assert_eq!(listed, Ok(others));
    }

    #[test]
    fn a_file_changed_since_its_mark_is_listed_again() {
        let setup = Setup::new();
        setup.mark(BEFORE_THE_LAST_COMMIT, |_| true);

        let listed = setup.listed(IID);

        let never_marked = ["data/big.txt", "public/logo.png"];
        let changed_since_marked = [
            "config",
            "docs/current.md",
            "docs/legacy.txt",
            "tools/build.sh",
            "tools/deploy.sh",
            "tools/setup.cmd",
            "vendor/ui",
        ];
        let wanted = [
            "config",
            "data/big.txt",
            "docs/current.md",
            "docs/legacy.txt",
            "public/logo.png",
            "tools/build.sh",
            "tools/deploy.sh",
            "tools/setup.cmd",
            "vendor/ui",
        ];
        assert_eq!(listed, Ok(wanted.map(str::to_owned).to_vec()));
        let marked = setup.range(BEFORE_THE_LAST_COMMIT);
        for path in changed_since_marked {
            assert!(
                marked.entries().iter().any(|entry| entry.path == path),
                "{path}"
            );
        }
        for path in never_marked {
            assert!(
                marked.entries().iter().all(|entry| entry.path != path),
                "{path}"
            );
        }
    }

    #[test]
    fn every_file_reviewed_lists_nothing() {
        let setup = Setup::new();
        setup.mark(MERGE_REQUEST_12, |_| true);

        assert_eq!(setup.listed(IID), Ok(Vec::new()));
    }

    #[test]
    fn a_window_showing_the_merge_request_does_not_stop_it() {
        let setup = Setup::new();
        setup.mark(MERGE_REQUEST_12, |path| path.starts_with("src/"));
        let before = setup.listed(IID);

        let range_dir = range_folder(&app_folder(setup.data.path()));
        let _window = PairLock::take(&range_dir, &setup.resolved(MERGE_REQUEST_12)).unwrap();

        assert_eq!(setup.listed(IID), before);
        assert_ne!(before, Ok(setup.all_paths()));
    }

    #[test]
    fn the_marks_are_read_never_written() {
        let setup = Setup::new();
        setup.listed(IID).unwrap();
        assert!(!setup.reviewed_dir().exists());

        setup.mark(MERGE_REQUEST_12, |path| path.starts_with("docs/"));
        let before = files_under(&setup.reviewed_dir());
        setup.listed(IID).unwrap();

        assert!(!before.is_empty());
        assert_eq!(files_under(&setup.reviewed_dir()), before);
    }

    #[test]
    fn an_unknown_merge_request_is_refused_in_one_line() {
        let setup = Setup::new();

        let refused = setup.listed(MergeRequestIid(99));

        let line = "!99 is not an open merge request of this repository's GitLab project.";
        assert_eq!(refused, Err(line.to_owned()));
    }

    #[test]
    fn a_merged_merge_request_is_refused() {
        let setup = Setup::new();

        let refused = setup.listed(MergeRequestIid(15));

        let line = "!15 is not an open merge request of this repository's GitLab project.";
        assert_eq!(refused, Err(line.to_owned()));
    }

    #[test]
    fn a_broken_marks_file_is_refused_by_name() {
        let setup = Setup::new();
        setup.mark(MERGE_REQUEST_12, |_| true);
        let marks = files_under(&setup.reviewed_dir())
            .into_keys()
            .find(|path| path.ends_with("reviewed.json"))
            .unwrap();
        std::fs::write(&marks, "{").unwrap();

        let refused = setup.listed(IID).unwrap_err();

        let named = format!("the reviewed marks {} cannot be read: ", marks.display());
        assert!(refused.starts_with(&named), "{refused}");
        assert!(!refused.contains('\n'), "{refused}");
    }

    #[test]
    fn without_glab_the_refusal_names_glab() {
        let setup = Setup::new();

        let refused = unreviewed(&setup.gitlab.root(), None, IID, &setup.reviewed_dir());

        assert_eq!(
            refused,
            Err("glab is not installed (not found on PATH)".to_owned())
        );
    }
}

#[test]
fn a_folder_without_gitlab_is_refused_by_name() {
    let folder = TempDir::new().unwrap();

    let refused = unreviewed(folder.path(), None, IID, folder.path());

    let line = format!(
        "{} is not in a git repository with a remote on a GitLab server",
        folder.path().display()
    );
    assert_eq!(refused, Err(line));
}

/// A writer whose reader is gone, or that fails as `kind` says.
struct Failing {
    kind: io::ErrorKind,
}

impl Write for Failing {
    fn write(&mut self, _bytes: &[u8]) -> io::Result<usize> {
        Err(self.kind.into())
    }

    fn flush(&mut self) -> io::Result<()> {
        Err(self.kind.into())
    }
}

fn paths() -> Vec<String> {
    vec!["src/board/board.ts".to_owned(), "docs/a b.md".to_owned()]
}

#[test]
fn a_reader_gone_ends_quietly() {
    let mut gone = Failing {
        kind: io::ErrorKind::BrokenPipe,
    };

    let ending = ending_after_writing(write_paths(&mut gone, &paths()));

    let quiet = Ending {
        exit: Exit::Success,
        message: None,
    };
    assert_eq!(ending, quiet);
}

#[test]
fn another_write_error_is_one_line_and_exit_two() {
    let mut full = Failing {
        kind: io::ErrorKind::StorageFull,
    };

    let ending = ending_after_writing(write_paths(&mut full, &paths()));

    assert_eq!(ending.exit, Exit::Failure);
    let message = ending.message.unwrap();
    assert!(message.starts_with("cannot write the paths: "), "{message}");
}

#[test]
fn paths_end_each_with_a_newline() {
    let mut out = Vec::new();
    write_paths(&mut out, &paths()).unwrap();
    assert_eq!(out, b"src/board/board.ts\ndocs/a b.md\n");

    let mut none = Vec::new();
    write_paths(&mut none, &[]).unwrap();
    assert_eq!(none, b"");
}
