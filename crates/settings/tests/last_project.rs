#![cfg(test)]

use std::fs;
use std::path::PathBuf;

use tempfile::TempDir;
use yamt_settings::{Error, last_project, remember_project};

fn data_folder() -> (TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("data").join("yamt");
    (dir, folder)
}

#[test]
fn nothing_is_remembered_before_the_first_window() {
    let (_dir, folder) = data_folder();

    assert_eq!(last_project(&folder).unwrap(), None);
}

#[test]
fn the_last_root_written_is_the_one_read() {
    let (_dir, folder) = data_folder();

    remember_project(&folder, "/work/first").unwrap();
    remember_project(&folder, "/work/second").unwrap();

    assert_eq!(
        last_project(&folder).unwrap(),
        Some("/work/second".to_owned())
    );
    assert_eq!(
        fs::read_to_string(folder.join("last-project")).unwrap(),
        "/work/second\n"
    );
}

#[test]
fn remembering_creates_the_folder() {
    let (_dir, folder) = data_folder();
    assert!(!folder.exists());

    remember_project(&folder, "/work/project").unwrap();

    let names: Vec<_> = fs::read_dir(&folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(names, ["last-project"]);
}

#[test]
fn a_relative_or_empty_line_is_broken() {
    let (_dir, folder) = data_folder();
    fs::create_dir_all(&folder).unwrap();
    for text in ["work/project\n", "\n", ""] {
        fs::write(folder.join("last-project"), text).unwrap();

        let error = last_project(&folder).unwrap_err();

        assert!(matches!(error, Error::Broken { .. }), "{text:?}: {error:?}");
    }
}

#[test]
fn a_crlf_line_reads_as_its_root() {
    let (_dir, folder) = data_folder();
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("last-project"), "/work/project\r\n").unwrap();

    assert_eq!(
        last_project(&folder).unwrap(),
        Some("/work/project".to_owned())
    );
}

#[test]
fn an_unreadable_file_is_read_failed() {
    let (_dir, folder) = data_folder();
    fs::create_dir_all(folder.join("last-project")).unwrap();

    let error = last_project(&folder).unwrap_err();

    assert!(matches!(error, Error::ReadFailed { .. }), "{error:?}");
}
