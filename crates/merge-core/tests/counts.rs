#![cfg(test)]

use proptest::option;
use proptest::prelude::*;
use yamt_merge_core::{
    ChunkKind, LineCounts, Options, apply_non_conflicting, compute_chunks, line_counts,
};

#[expect(
    dead_code,
    reason = "the counts use the text generators, not `content`"
)]
mod texts;

use texts::{LAST_LINE, doc, edits};

const MAX_LINES: usize = 10;
const MAX_EDITS: usize = 5;
const CASES: u32 = 512;
const APART: &str = "=1=\n=2=\n=3=\n";

#[derive(Clone, Debug)]
struct Triple {
    base: String,
    local: String,
    remote: String,
}

fn triple() -> impl Strategy<Value = Triple> {
    let side = || (edits(MAX_EDITS), option::of(LAST_LINE));
    (doc(MAX_LINES), side(), side()).prop_map(
        |(base, (local_edits, local_last), (remote_edits, remote_last))| Triple {
            local: base.edited(&local_edits, local_last).text(),
            remote: base.edited(&remote_edits, remote_last).text(),
            base: base.text(),
        },
    )
}

fn edited() -> impl Strategy<Value = (texts::Doc, String)> {
    (doc(MAX_LINES), edits(MAX_EDITS), option::of(LAST_LINE)).prop_filter_map(
        "unchanged",
        |(base, edits, last)| {
            let edited = base.edited(&edits, last).text();
            (edited != base.text()).then_some((base, edited))
        },
    )
}

fn conflict_free_triple() -> impl Strategy<Value = Triple> {
    let local_only = edited().prop_map(|(base, local)| Triple {
        remote: base.text(),
        base: base.text(),
        local,
    });
    let remote_only = edited().prop_map(|(base, remote)| Triple {
        local: base.text(),
        base: base.text(),
        remote,
    });
    let both_same = edited().prop_map(|(base, local)| Triple {
        base: base.text(),
        remote: local.clone(),
        local,
    });
    let both_apart = (edited(), edited()).prop_map(|((first, local), (second, remote))| Triple {
        base: first.text() + APART + &second.text(),
        local: local + APART + &second.text(),
        remote: first.text() + APART + &remote,
    });
    prop_oneof![local_only, remote_only, both_same, both_apart]
}

fn counts_of(base: &str, local: &str, remote: &str) -> LineCounts {
    line_counts(&compute_chunks(base, local, remote, &Options::default()))
}

fn line_count(text: &str) -> i64 {
    i64::try_from(text.split_inclusive('\n').count()).unwrap()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CASES))]

    // Catches a count that reads a side by its pane instead of by the chunk's changed side.
    #[test]
    fn counts_do_not_depend_on_which_side_is_local(triple in triple()) {
        prop_assert_eq!(
            counts_of(&triple.base, &triple.local, &triple.remote),
            counts_of(&triple.base, &triple.remote, &triple.local)
        );
    }

    // Catches a count for lines no side changed.
    #[test]
    fn unchanged_sides_count_nothing(text in doc(MAX_LINES)) {
        let text = text.text();
        prop_assert_eq!(counts_of(&text, &text, &text), LineCounts::default());
    }

    // Catches identical changes counted as a conflict.
    #[test]
    fn equal_sides_have_no_conflict_lines(triple in triple()) {
        let counts = counts_of(&triple.base, &triple.local, &triple.local);
        prop_assert_eq!(counts.conflicting, 0);
    }

    // Catches added or deleted lines read from the wrong range of a chunk.
    #[test]
    fn without_conflicts_added_minus_deleted_is_the_line_delta(triple in conflict_free_triple()) {
        let chunks = compute_chunks(&triple.base, &triple.local, &triple.remote, &Options::default());
        prop_assume!(chunks.iter().all(|chunk| chunk.kind != ChunkKind::Conflict));
        let counts = line_counts(&chunks);
        let merged = apply_non_conflicting(&triple.base, &triple.local, &triple.remote, &chunks);
        prop_assert_eq!(
            i64::from(counts.added) - i64::from(counts.deleted),
            line_count(&merged) - line_count(&triple.base)
        );
    }
}
