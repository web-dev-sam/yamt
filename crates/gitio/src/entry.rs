use std::path::{Path, PathBuf};

use crate::{Error, Result};

const SHA1_HEX_LEN: usize = 40;
const SHA256_HEX_LEN: usize = 64;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Oid(String);

impl Oid {
    pub fn parse(hex: &str) -> Result<Oid> {
        let valid_len = hex.len() == SHA1_HEX_LEN || hex.len() == SHA256_HEX_LEN;
        let valid_chars = hex
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'));
        if valid_len && valid_chars {
            Ok(Oid(hex.to_owned()))
        } else {
            Err(Error::UnexpectedOutput {
                command: "oid",
                output: hex.to_owned(),
            })
        }
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// An index stage, named as git names it: 1 base, 2 ours (HEAD), 3 theirs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Base,
    Ours,
    Theirs,
}

impl Stage {
    fn from_index_number(number: &str) -> Option<Stage> {
        match number {
            "1" => Some(Stage::Base),
            "2" => Some(Stage::Ours),
            "3" => Some(Stage::Theirs),
            _ => None,
        }
    }

    fn index_number(self) -> u8 {
        match self {
            Stage::Base => 1,
            Stage::Ours => 2,
            Stage::Theirs => 3,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StageEntry {
    pub mode: u32,
    pub oid: Oid,
    pub stage: Stage,
    pub path: PathBuf,
}

impl StageEntry {
    /// A regular file (mode type bits `0o100000`), not a link or a submodule.
    #[must_use]
    pub fn is_regular_file(&self) -> bool {
        self.mode & FILE_TYPE_BITS == REGULAR_FILE
    }
}

pub(crate) const LS_FILES: &str = "ls-files";
const OCTAL: u32 = 8;
/// git's object modes (git `cache.h` `S_IFMT`, `S_IFREG`): the type bits and a regular file's.
const FILE_TYPE_BITS: u32 = 0o170_000;
const REGULAR_FILE: u32 = 0o100_000;

// git-ls-files(1) `-z`: records `<mode> SP <oid> SP <stage> TAB <path> NUL`, path unquoted; `command` printed them.
pub(crate) fn parse_unmerged(output: &[u8], command: &'static str) -> Result<Vec<StageEntry>> {
    let mut entries = Vec::new();
    for record in output.split(|&byte| byte == b'\0') {
        if record.is_empty() {
            continue;
        }
        let entry = parse_record(record).ok_or_else(|| Error::UnexpectedOutput {
            command,
            output: String::from_utf8_lossy(record).into_owned(),
        })?;
        entries.push(entry);
    }
    Ok(entries)
}

fn parse_record(record: &[u8]) -> Option<StageEntry> {
    let tab = record.iter().position(|&byte| byte == b'\t')?;
    let (meta, path) = (record.get(..tab)?, record.get(tab + 1..)?);
    let mut fields = std::str::from_utf8(meta).ok()?.split(' ');
    let mode = mode_from_git(fields.next()?)?;
    let oid = Oid::parse(fields.next()?).ok()?;
    let stage = Stage::from_index_number(fields.next()?)?;
    if fields.next().is_some() || path.is_empty() {
        return None;
    }
    let path = path_from_git(path);
    Some(StageEntry {
        mode,
        oid,
        stage,
        path,
    })
}

pub(crate) fn mode_from_git(text: &str) -> Option<u32> {
    u32::from_str_radix(text, OCTAL).ok()
}

pub(crate) fn index_info(entries: &[StageEntry]) -> Vec<u8> {
    let mut first_entry_of_each_path: Vec<&StageEntry> = Vec::new();
    for entry in entries {
        if !first_entry_of_each_path
            .iter()
            .any(|first| first.path == entry.path)
        {
            first_entry_of_each_path.push(entry);
        }
    }
    let mut input = Vec::new();
    for first in first_entry_of_each_path {
        push_removal_record(&mut input, first);
        for entry in entries.iter().filter(|entry| entry.path == first.path) {
            push_stage_record(&mut input, entry);
        }
    }
    input
}

// git-update-index(1) "USING --INDEX-INFO": a higher stage is placed by first removing
// the path with a mode-0 record, then feeding `<mode> SP <oid> SP <stage> TAB <path>`.
fn push_removal_record(input: &mut Vec<u8>, entry: &StageEntry) {
    let zero_oid = "0".repeat(entry.oid.as_str().len());
    input.extend_from_slice(format!("0 {zero_oid}\t").as_bytes());
    push_path(input, &entry.path);
}

fn push_stage_record(input: &mut Vec<u8>, entry: &StageEntry) {
    let (mode, oid, stage) = (entry.mode, entry.oid.as_str(), entry.stage.index_number());
    input.extend_from_slice(format!("{mode:o} {oid} {stage}\t").as_bytes());
    push_path(input, &entry.path);
}

fn push_path(input: &mut Vec<u8>, path: &Path) {
    input.extend_from_slice(path.as_os_str().as_encoded_bytes());
    input.push(b'\0');
}

#[cfg(unix)]
pub(crate) fn path_from_git(bytes: &[u8]) -> PathBuf {
    use std::os::unix::ffi::OsStrExt;
    PathBuf::from(std::ffi::OsStr::from_bytes(bytes))
}

// Git for Windows keeps paths as UTF-8 and cannot check out one that is not, so `-z` output is UTF-8
// (git-for-windows `compat/mingw.c`, `xutftowcs_path`).
#[cfg(not(unix))]
pub(crate) fn path_from_git(bytes: &[u8]) -> PathBuf {
    PathBuf::from(String::from_utf8_lossy(bytes).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    const OID: &str = "0123456789abcdef0123456789abcdef01234567";

    #[test]
    fn ls_files_record_parses_into_stage_entry() {
        let output = format!("100644 {OID} 2\tdir/a b.txt\0");
        let entries = parse_unmerged(output.as_bytes(), LS_FILES).unwrap();
        let expected = StageEntry {
            mode: 0o100_644,
            oid: Oid::parse(OID).unwrap(),
            stage: Stage::Ours,
            path: PathBuf::from("dir/a b.txt"),
        };
        assert_eq!(entries, vec![expected]);
    }

    #[test]
    fn stage_zero_record_is_unexpected_output() {
        let output = format!("100644 {OID} 0\ta.txt\0");
        let error = parse_unmerged(output.as_bytes(), LS_FILES).unwrap_err();
        assert!(matches!(
            error,
            Error::UnexpectedOutput {
                command: LS_FILES,
                ..
            }
        ));
    }

    #[test]
    fn oid_rejects_uppercase_and_wrong_length() {
        assert!(Oid::parse(&OID.to_uppercase()).is_err());
        assert!(Oid::parse(&OID[1..]).is_err());
    }

    #[test]
    fn only_a_regular_file_s_mode_is_a_regular_file() {
        let entry = |mode| StageEntry {
            mode,
            oid: Oid::parse(OID).unwrap(),
            stage: Stage::Base,
            path: PathBuf::from("a"),
        };
        for mode in [0o100_644, 0o100_755] {
            assert!(entry(mode).is_regular_file(), "{mode:o}");
        }
        for mode in [0o120_000, 0o160_000, 0o040_000] {
            assert!(!entry(mode).is_regular_file(), "{mode:o}");
        }
    }
}
