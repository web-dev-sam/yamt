use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use tempfile::TempDir;
use yamt_conflict_repo::git_ok;
use yamt_range::Range;
use yamt_reviewed::{Error, unreviewed_paths};

use crate::fixture::{
    REVIEWED_FILE, TEXTS_FOLDER, THREE_DOTS, commit, mark, open, range, range_folder, repo,
    review_of,
};

const LOCK_FILE: &str = "lock";
const LOCK_WAIT: Duration = Duration::from_secs(10);

fn unreviewed(data: &TempDir, range: &Range) -> Vec<String> {
    unreviewed_paths(data.path(), &review_of(range), range).unwrap()
}

fn listed_paths(range: &Range) -> Vec<String> {
    range
        .entries()
        .iter()
        .map(|entry| entry.path.clone())
        .collect()
}

/// Every file under `folder` by its path relative to it, with its bytes.
fn folder_bytes(folder: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    let mut folders = vec![folder.to_owned()];
    while let Some(next) = folders.pop() {
        for entry in fs::read_dir(&next).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else {
                let bytes = fs::read(&path).unwrap();
                files.insert(path.strip_prefix(folder).unwrap().to_owned(), bytes);
            }
        }
    }
    files
}

#[test]
fn unreviewed_paths_are_the_unmarked_and_changed_files_in_list_order() {
    let repo = repo();
    let data = tempfile::tempdir().unwrap();
    let before = range(&repo, THREE_DOTS);
    mark(
        &mut open(&data, &before),
        &before,
        &["a.txt", "b.txt", "bin.dat"],
    );

    commit(&repo, "a.txt", b"a2\n");
    commit(&repo, "new.txt", b"new\n");
    let after = range(&repo, THREE_DOTS);

    let expected: Vec<String> = listed_paths(&after)
        .into_iter()
        .filter(|path| ["a.txt", "gone.txt", "new.txt"].contains(&path.as_str()))
        .collect();
    assert_eq!(expected, ["a.txt", "gone.txt", "new.txt"]);
    assert_eq!(unreviewed(&data, &after), expected);
}

#[test]
fn unreviewed_paths_without_a_marks_folder_are_every_listed_path_and_create_nothing() {
    let repo = repo();
    let data = tempfile::tempdir().unwrap();
    let range = range(&repo, THREE_DOTS);

    assert_eq!(unreviewed(&data, &range), listed_paths(&range));
    assert!(!range_folder(&data, &range).exists());
    assert_eq!(fs::read_dir(data.path()).unwrap().count(), 0);
}

#[test]
fn unreviewed_paths_leave_the_marks_folder_byte_for_byte() {
    let repo = repo();
    let data = tempfile::tempdir().unwrap();
    let before = range(&repo, THREE_DOTS);
    mark(&mut open(&data, &before), &before, &["a.txt", "b.txt"]);
    let folder = range_folder(&data, &before);
    fs::remove_file(folder.join(LOCK_FILE)).unwrap();
    fs::write(
        folder.join(TEXTS_FOLDER).join("0".repeat(40)),
        "kept by no mark\n",
    )
    .unwrap();
    git_ok(repo.path(), &["mv", "b.txt", "c.txt"]).unwrap();
    git_ok(repo.path(), &["commit", "--quiet", "-m", "rename"]).unwrap();
    let after = range(&repo, THREE_DOTS);
    let on_disk = folder_bytes(&folder);

    let answer = unreviewed(&data, &after);

    assert_eq!(answer, ["bin.dat", "c.txt", "gone.txt"]);
    assert_eq!(folder_bytes(&folder), on_disk);
    assert!(!folder.join(LOCK_FILE).exists());
}

#[test]
fn unreviewed_paths_do_not_wait_for_a_window_s_lock() {
    let repo = repo();
    let data = tempfile::tempdir().unwrap();
    let range = range(&repo, THREE_DOTS);
    mark(&mut open(&data, &range), &range, &["a.txt"]);
    let expected = unreviewed(&data, &range);
    let held = fs::File::open(range_folder(&data, &range).join(LOCK_FILE)).unwrap();
    held.lock().unwrap();

    let (answered, answer) = mpsc::channel();
    let reviewed_dir = data.path().to_owned();
    thread::spawn(move || {
        let paths = unreviewed_paths(&reviewed_dir, &review_of(&range), &range);
        answered.send(paths.unwrap()).unwrap();
    });

    assert_eq!(answer.recv_timeout(LOCK_WAIT).unwrap(), expected);
    held.unlock().unwrap();
}

/// The error `unreviewed_paths` answers for a `reviewed.json` holding `json`, after checking that the folder still
/// holds that file alone, unchanged; with the file's path.
fn refused(json: &str) -> (Error, PathBuf) {
    let repo = repo();
    let range = range(&repo, THREE_DOTS);
    let data = tempfile::tempdir().unwrap();
    let folder = range_folder(&data, &range);
    fs::create_dir_all(&folder).unwrap();
    let path = folder.join(REVIEWED_FILE);
    fs::write(&path, json).unwrap();

    let error = unreviewed_paths(data.path(), &review_of(&range), &range).unwrap_err();

    assert_eq!(fs::read_to_string(&path).unwrap(), json);
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 1);
    (error, path)
}

#[test]
fn unreviewed_paths_refuse_a_newer_or_broken_file_by_name() {
    let (newer, path) = refused(r#"{"format":2}"#);
    assert!(
        matches!(&newer, Error::NewerFormat { path: refused, format: 2 } if *refused == path),
        "{newer:?}"
    );

    let (broken, path) = refused("{");
    assert!(
        matches!(&broken, Error::Broken { path: refused, .. } if *refused == path),
        "{broken:?}"
    );
}
