use std::collections::HashMap;
use std::path::Path;
use std::time::Instant;

use yamt_gitio::{BlobReader, Oid, Repo, Stage, StageEntry};
use yamt_merge_core::{
    LineCounts, MAX_TEXT_BYTES, Options, compute_chunks, decode_texts, line_counts,
};

use crate::page::count;
use crate::{ConflictCount, NotCountedReason};

const SHOWN_PATHS: usize = 5;

/// The design's §2.1 count of one conflicting merge's stages (stage 2 the target, stage 3 the source), every
/// read without a fetch; `TooSlow` once `deadline` has passed between two files, `GitFailed` on a read error.
pub(crate) fn conflict_count(
    repo: &Repo,
    stages: &[StageEntry],
    deadline: Instant,
) -> ConflictCount {
    let files = conflicted_files(stages);
    let paths = files
        .iter()
        .take(SHOWN_PATHS)
        .map(|file| file.path.to_string_lossy().into_owned())
        .collect();
    let more_paths = count(files.len().saturating_sub(SHOWN_PATHS));
    let (text_files, not_text): (Vec<&ConflictedFile>, Vec<&ConflictedFile>) =
        files.iter().partition(|file| file.may_be_text());
    match lines_read(repo, &text_files, deadline) {
        Ok(LinesRead {
            lines,
            not_text: unread,
        }) => ConflictCount::Counted {
            lines,
            paths,
            more_paths,
            not_text: count(not_text.len()).saturating_add(unread),
        },
        Err(why) => ConflictCount::NotCounted { why },
    }
}

/// One conflicted path and its stages, as `git merge` would leave them in the index.
struct ConflictedFile<'a> {
    path: &'a Path,
    stages: Vec<&'a StageEntry>,
}

impl ConflictedFile<'_> {
    fn stage(&self, stage: Stage) -> Option<&Oid> {
        let entry = self.stages.iter().find(|entry| entry.stage == stage);
        entry.map(|entry| &entry.oid)
    }

    /// The merge window's file rule before any byte is read (`yamt_session` `open.rs`): every stage a regular
    /// file, a side left, a UTF-8 path.
    fn may_be_text(&self) -> bool {
        let has_a_side = self.stage(Stage::Ours).is_some() || self.stage(Stage::Theirs).is_some();
        let all_regular = self.stages.iter().all(|entry| entry.is_regular_file());
        has_a_side && all_regular && self.path.to_str().is_some()
    }

    /// Base (empty when missing), the source and the target, a missing side read as base.
    fn sides(&self, blobs: &mut BlobReader) -> yamt_gitio::Result<[Vec<u8>; 3]> {
        let base = match self.stage(Stage::Base) {
            Some(id) => blobs.read(id)?,
            None => Vec::new(),
        };
        let source = match self.stage(Stage::Theirs) {
            Some(id) => blobs.read(id)?,
            None => base.clone(),
        };
        let target = match self.stage(Stage::Ours) {
            Some(id) => blobs.read(id)?,
            None => base.clone(),
        };
        Ok([base, source, target])
    }
}

/// `stages` grouped by path, in the order each path first appears.
fn conflicted_files(stages: &[StageEntry]) -> Vec<ConflictedFile<'_>> {
    let mut files: Vec<ConflictedFile> = Vec::new();
    for entry in stages {
        match files.iter_mut().find(|file| file.path == entry.path) {
            Some(file) => file.stages.push(entry),
            None => files.push(ConflictedFile {
                path: &entry.path,
                stages: vec![entry],
            }),
        }
    }
    files
}

/// The lines of the files read as text, and how many files were not text after all.
struct LinesRead {
    lines: LineCounts,
    not_text: u32,
}

/// Sizes first, so a side over `MAX_TEXT_BYTES` is never read; then each other file's three sides, one file in
/// memory at a time, through the window's own chunk call: local = the source, remote = the target.
fn lines_read(
    repo: &Repo,
    files: &[&ConflictedFile],
    deadline: Instant,
) -> Result<LinesRead, NotCountedReason> {
    let mut counted = LinesRead {
        lines: LineCounts::default(),
        not_text: 0,
    };
    let size_by_id = blob_sizes(repo, files)?;
    let is_small = |entry: &&StageEntry| {
        let size = size_by_id.get(&entry.oid);
        size.is_some_and(|&size| size <= MAX_TEXT_BYTES)
    };
    let small: Vec<&&ConflictedFile> = files
        .iter()
        .filter(|file| file.stages.iter().all(is_small))
        .collect();
    counted.not_text = count(files.len() - small.len());
    if small.is_empty() {
        return Ok(counted);
    }
    let mut blobs = repo
        .local_blob_reader()
        .map_err(|error| read_failed(&error))?;
    for file in small {
        let sides = file
            .sides(&mut blobs)
            .map_err(|error| read_failed(&error))?;
        match decode_texts(sides) {
            Ok([base, local, remote]) => {
                let chunks = compute_chunks(&base, &local, &remote, &Options::default());
                add(&mut counted.lines, line_counts(&chunks));
            }
            Err(_) => counted.not_text = counted.not_text.saturating_add(1),
        }
        if Instant::now() > deadline {
            return Err(NotCountedReason::TooSlow);
        }
    }
    Ok(counted)
}

/// Each stage's blob size, from one `cat-file --batch-check` that never fetches; a blob the clone lacks is
/// `GitFailed`.
fn blob_sizes(
    repo: &Repo,
    files: &[&ConflictedFile],
) -> Result<HashMap<Oid, usize>, NotCountedReason> {
    let ids: Vec<Oid> = files
        .iter()
        .flat_map(|file| file.stages.iter().map(|entry| entry.oid.clone()))
        .collect();
    let sizes = repo
        .local_blob_sizes(&ids)
        .map_err(|error| read_failed(&error))?;
    let mut by_id = HashMap::new();
    for (id, size) in ids.into_iter().zip(sizes) {
        let size = size.ok_or(NotCountedReason::GitFailed)?;
        by_id.insert(id, usize::try_from(size).unwrap_or(usize::MAX));
    }
    Ok(by_id)
}

fn read_failed(error: &yamt_gitio::Error) -> NotCountedReason {
    tracing::debug!(%error, "the conflict count could not read the merge's stages");
    NotCountedReason::GitFailed
}

fn add(total: &mut LineCounts, file: LineCounts) {
    total.added = total.added.saturating_add(file.added);
    total.deleted = total.deleted.saturating_add(file.deleted);
    total.conflicting = total.conflicting.saturating_add(file.conflicting);
}

#[cfg(test)]
mod tests;
