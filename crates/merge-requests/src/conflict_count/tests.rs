use std::path::PathBuf;
use std::time::Duration;

use yamt_conflict_repo::{ConflictFile, FileKind, TempDir, diverged_repo};
use yamt_gitio::MergeOutcome;

use super::*;

const MERGE_TIMEOUT: Duration = Duration::from_secs(30);
const UNKNOWN_ID: &str = "0123456789abcdef0123456789abcdef01234567";

fn regular<'a>(
    path: &'a str,
    base: Option<&'a [u8]>,
    source: Option<&'a [u8]>,
    target: Option<&'a [u8]>,
) -> ConflictFile<'a> {
    ConflictFile {
        path,
        kind: FileKind::Regular,
        base,
        local: source,
        remote: target,
    }
}

/// A repository whose `local` is the source and `remote` the target, and the stages of the check's merge of them
/// (`merge_tree(target, source)`).
fn merged(files: &[ConflictFile]) -> (TempDir, Repo, Vec<StageEntry>) {
    let dir = diverged_repo(files).unwrap();
    let repo = Repo::discover(dir.path()).unwrap();
    let source = repo.commit_named("local").unwrap().unwrap();
    let target = repo.commit_named("remote").unwrap().unwrap();
    let MergeOutcome::Conflicts { stages } =
        repo.merge_tree(&target, &source, MERGE_TIMEOUT).unwrap()
    else {
        panic!("the merge is clean");
    };
    (dir, repo, stages)
}

fn count_of(files: &[ConflictFile]) -> ConflictCount {
    let (_dir, repo, stages) = merged(files);
    conflict_count(&repo, &stages, Instant::now() + MERGE_TIMEOUT)
}

fn lines(added: u32, deleted: u32, conflicting: u32) -> LineCounts {
    LineCounts {
        added,
        deleted,
        conflicting,
    }
}

fn counted(lines: LineCounts, paths: &[&str], more_paths: u32, not_text: u32) -> ConflictCount {
    ConflictCount::Counted {
        lines,
        paths: paths.iter().map(|path| (*path).to_owned()).collect(),
        more_paths,
        not_text,
    }
}

#[test]
fn more_than_five_conflicted_paths_name_the_first_five_in_git_s_order_and_count_the_rest() {
    let names = [
        "f7.txt", "f1.txt", "f2.txt", "f6.txt", "f3.txt", "f5.txt", "f4.txt",
    ];
    let files: Vec<ConflictFile> = names
        .iter()
        .map(|name| regular(name, Some(b"base\n"), Some(b"source\n"), Some(b"target\n")))
        .collect();

    let count = count_of(&files);

    let shown = ["f1.txt", "f2.txt", "f3.txt", "f4.txt", "f5.txt"];
    assert_eq!(count, counted(lines(0, 0, 14), &shown, 2, 0));
}

#[cfg(unix)]
#[test]
fn a_link_and_a_binary_file_are_listed_as_not_text_and_add_no_lines() {
    let link = ConflictFile {
        path: "link",
        kind: FileKind::Symlink,
        base: Some(b"base"),
        local: Some(b"source"),
        remote: Some(b"target"),
    };
    let binary = regular(
        "logo.bin",
        Some(b"\0base"),
        Some(b"\0source"),
        Some(b"\0target"),
    );

    let count = count_of(&[link, binary]);

    assert_eq!(count, counted(lines(0, 0, 0), &["link", "logo.bin"], 0, 2));
}

#[test]
fn a_side_over_the_size_limit_is_not_text() {
    let large = "source\n".repeat(MAX_TEXT_BYTES / "source\n".len() + 1);
    let files = [regular(
        "large.txt",
        Some(b"base\n"),
        Some(large.as_bytes()),
        Some(b"target\n"),
    )];

    let count = count_of(&files);

    assert_eq!(count, counted(lines(0, 0, 0), &["large.txt"], 0, 1));
}

#[test]
fn a_file_one_side_deleted_counts_the_other_side_s_change_against_base() {
    let files = [
        regular(
            "deleted_by_target.txt",
            Some(b"a\nb\nc\n"),
            Some(b"a\nB\nc\n"),
            None,
        ),
        regular(
            "deleted_by_source.txt",
            Some(b"a\nb\nc\n"),
            None,
            Some(b"a\nb\nC\nD\n"),
        ),
    ];

    let count = count_of(&files);

    let paths = ["deleted_by_source.txt", "deleted_by_target.txt"];
    assert_eq!(count, counted(lines(3, 2, 0), &paths, 0, 0));
}

#[test]
fn the_source_is_local_and_the_target_remote_as_in_resolve_s_window() {
    let base = b"a\nb\nc\nd\ne\nf\ng\n";
    let source = b"a\nSOURCE\nc\nd\ne\nF1\nF2\ng\n";
    let target = b"a\nTARGET\nc\nd\ne\nf\ng\n";
    let files = [regular("card.ts", Some(base), Some(source), Some(target))];

    let count = count_of(&files);

    assert_eq!(count, counted(lines(2, 1, 2), &["card.ts"], 0, 0));
}

#[test]
fn a_count_past_its_deadline_is_too_slow() {
    let files = [regular(
        "a.txt",
        Some(b"base\n"),
        Some(b"source\n"),
        Some(b"target\n"),
    )];
    let (_dir, repo, stages) = merged(&files);

    let count = conflict_count(&repo, &stages, Instant::now());

    let too_slow = ConflictCount::NotCounted {
        why: NotCountedReason::TooSlow,
    };
    assert_eq!(count, too_slow);
}

#[test]
fn a_blob_the_repository_lacks_is_a_git_failure() {
    let files = [regular(
        "a.txt",
        Some(b"base\n"),
        Some(b"source\n"),
        Some(b"target\n"),
    )];
    let (_dir, repo, mut stages) = merged(&files);
    stages[0].oid = Oid::parse(UNKNOWN_ID).unwrap();

    let count = conflict_count(&repo, &stages, Instant::now() + MERGE_TIMEOUT);

    let git_failed = ConflictCount::NotCounted {
        why: NotCountedReason::GitFailed,
    };
    assert_eq!(count, git_failed);
}

#[cfg(unix)]
#[test]
fn a_path_that_is_not_utf8_is_not_text_and_listed_lossily() {
    use std::os::unix::ffi::OsStrExt;
    let files = [regular(
        "a.txt",
        Some(b"base\n"),
        Some(b"source\n"),
        Some(b"target\n"),
    )];
    let (_dir, repo, mut stages) = merged(&files);
    for entry in &mut stages {
        entry.path = PathBuf::from(std::ffi::OsStr::from_bytes(b"caf\xe9.txt"));
    }

    let count = conflict_count(&repo, &stages, Instant::now() + MERGE_TIMEOUT);

    assert_eq!(count, counted(lines(0, 0, 0), &["caf\u{fffd}.txt"], 0, 1));
}

#[test]
fn a_conflict_no_file_shows_counts_nothing() {
    let files = [regular(
        "a.txt",
        Some(b"base\n"),
        Some(b"source\n"),
        Some(b"target\n"),
    )];
    let (_dir, repo, _) = merged(&files);

    let count = conflict_count(&repo, &[], Instant::now());

    assert_eq!(count, counted(lines(0, 0, 0), &[], 0, 0));
}
