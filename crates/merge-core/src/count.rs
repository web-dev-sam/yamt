use serde::Serialize;
use specta::Type;

use crate::chunk::{Chunk, ChunkKind};

/// One file's lines as the merge window shows its chunks: a change's lines added and deleted, a conflict's lines.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LineCounts {
    /// Lines a non-conflict chunk brings: its changed side's lines (`BothSame`: once).
    pub added: u32,
    /// Lines a non-conflict chunk replaces: its base lines.
    pub deleted: u32,
    /// Lines inside conflict chunks, both versions together: local plus remote.
    pub conflicting: u32,
}

impl LineCounts {
    /// Both counts summed field by field, each sum saturating at `u32::MAX`.
    #[must_use]
    pub fn saturating_add(self, other: LineCounts) -> LineCounts {
        LineCounts {
            added: self.added.saturating_add(other.added),
            deleted: self.deleted.saturating_add(other.deleted),
            conflicting: self.conflicting.saturating_add(other.conflicting),
        }
    }
}

/// The design's §2.1 table over `chunks`; every sum saturates at `u32::MAX`.
#[must_use]
pub fn line_counts(chunks: &[Chunk]) -> LineCounts {
    let mut counts = LineCounts::default();
    for chunk in chunks {
        let (added, deleted, conflicting) = match chunk.kind {
            ChunkKind::LocalOnly | ChunkKind::BothSame => (chunk.local.len, chunk.base.len, 0),
            ChunkKind::RemoteOnly => (chunk.remote.len, chunk.base.len, 0),
            ChunkKind::Conflict => (0, 0, chunk.local.len.saturating_add(chunk.remote.len)),
        };
        counts = counts.saturating_add(LineCounts {
            added,
            deleted,
            conflicting,
        });
    }
    counts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chunk::ChunkId;
    use crate::line::{BaseLine, LineRange, LocalLine, RemoteLine};

    fn chunk(kind: ChunkKind, base: u32, local: u32, remote: u32) -> Chunk {
        Chunk {
            id: ChunkId(0),
            kind,
            base: LineRange {
                start: BaseLine(0),
                len: base,
            },
            local: LineRange {
                start: LocalLine(0),
                len: local,
            },
            remote: LineRange {
                start: RemoteLine(0),
                len: remote,
            },
        }
    }

    fn counts(added: u32, deleted: u32, conflicting: u32) -> LineCounts {
        LineCounts {
            added,
            deleted,
            conflicting,
        }
    }

    #[test]
    fn a_local_change_adds_its_local_lines_and_deletes_its_base_lines() {
        let chunks = [chunk(ChunkKind::LocalOnly, 2, 3, 5)];
        assert_eq!(line_counts(&chunks), counts(3, 2, 0));
    }

    #[test]
    fn a_remote_change_adds_its_remote_lines_and_deletes_its_base_lines() {
        let chunks = [chunk(ChunkKind::RemoteOnly, 2, 3, 5)];
        assert_eq!(line_counts(&chunks), counts(5, 2, 0));
    }

    #[test]
    fn a_change_both_sides_made_counts_its_lines_once() {
        let chunks = [chunk(ChunkKind::BothSame, 2, 4, 4)];
        assert_eq!(line_counts(&chunks), counts(4, 2, 0));
    }

    #[test]
    fn a_conflict_counts_both_versions_and_no_change() {
        let chunks = [chunk(ChunkKind::Conflict, 2, 3, 5)];
        assert_eq!(line_counts(&chunks), counts(0, 0, 8));
    }

    #[test]
    fn counts_sum_over_every_chunk() {
        let chunks = [
            chunk(ChunkKind::LocalOnly, 1, 2, 1),
            chunk(ChunkKind::Conflict, 1, 1, 2),
            chunk(ChunkKind::RemoteOnly, 3, 1, 4),
            chunk(ChunkKind::Conflict, 0, 2, 2),
        ];
        assert_eq!(line_counts(&chunks), counts(6, 4, 7));
    }

    #[test]
    fn every_sum_saturates_at_the_largest_count() {
        let chunks = [
            chunk(ChunkKind::LocalOnly, u32::MAX, u32::MAX, 0),
            chunk(ChunkKind::BothSame, 1, 1, 1),
            chunk(ChunkKind::Conflict, 0, u32::MAX, 1),
            chunk(ChunkKind::Conflict, 0, 1, 0),
        ];
        assert_eq!(line_counts(&chunks), counts(u32::MAX, u32::MAX, u32::MAX));
    }
}
