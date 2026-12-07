use proptest::option;
use proptest::prelude::*;

use crate::texts::{LAST_LINE, doc, edits};

#[derive(Clone, Debug)]
pub struct Triple {
    pub base: String,
    pub local: String,
    pub remote: String,
}

pub fn triple(max_lines: usize, max_edits: usize) -> impl Strategy<Value = Triple> {
    let side = move || (edits(max_edits), option::of(LAST_LINE));
    (doc(max_lines), side(), side()).prop_map(
        |(base, (local_edits, local_last), (remote_edits, remote_last))| Triple {
            local: base.edited(&local_edits, local_last).text(),
            remote: base.edited(&remote_edits, remote_last).text(),
            base: base.text(),
        },
    )
}
