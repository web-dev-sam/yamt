use std::path::PathBuf;

use yamt_conflict_repo::TempDir;
use yamt_merge_requests::Glab;

/// !12's changes in `scripts/range-repo.sh`'s repository: the merge base to `feature`.
pub(crate) const MERGE_REQUEST_12: &str =
    "531ea52dfb892e20206010fb6cd6161d9c88964a..9c1ba3fc606a3776061d23006b83e2af2a357112";

fn in_this_repository(relative: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join(relative)
}

/// `scripts/range-repo.sh`'s repository, whose `origin` is the project `taskboard/taskboard`, and the fake glab on the
/// scenario `tests/glab/merge-requests`: a symlink beside its `glab.env`, never a file written here (ETXTBSY,
/// `tests/glab/README.md`).
pub(crate) struct FakeGitLab {
    repo: TempDir,
    _fake: TempDir,
    pub(crate) glab: Glab,
}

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
            glab: Glab::at(link),
        }
    }

    /// The repository's work tree.
    pub(crate) fn root(&self) -> PathBuf {
        self.repo.path().join("rr")
    }
}
