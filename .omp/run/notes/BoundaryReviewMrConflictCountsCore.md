# BoundaryReviewMrConflictCountsCore

Agent output (`agent://BoundaryReviewMrConflictCountsCore`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-07T11-28-34-760Z_01a25043-41c8-70d7-9791-3f127c29f649/BoundaryReviewMrConflictCountsCore.md), collected 2026-12-07T12:12:45.969Z.

{
  "verdict": "pass",
  "checked": [
    "Ownership: all source/doc files are in Owned; .omp/run/** are orchestrator artifacts; Cargo.toml, docs/**, .omp/skills/** untouched.",
    "Contract: WhyNotText, is_binary, decode_texts, LineCounts (Serialize+Type, camelCase), line_counts match the brief and lib.rs re-exports them; MAX_TEXT_BYTES unchanged (lib.rs:30).",
    "decode_sides keeps signature, exhaustive WhyNotText map (decode.rs:24-30); pub(crate) re-export keeps merge_data.rs:5, sides.rs:6, start.rs:10 resolving.",
    "PM1: text.rs/count.rs use only crate, serde, specta; no new crate edge. RS9 exhaustive match, RS6 sizes, RS8 unwrap test-only; no new state, so no state.md row is needed.",
    "No second text rule: session's BINARY_PROBE_LEN/is_binary/to_text deleted; range's `decoded` is plan #105's existing rule. `// Catches` comments follow repo convention.",
    "Deviations accepted: conflict-free generator + assume guard, expect(dead_code) on texts, doc backticks, session AGENTS wording, docs-keeper lines (design:250-262); DEFAULT_GAP risk fails loudly."
  ],
  "findings": [
    {
      "file": "crates/merge-core/tests/counts.rs",
      "line": 22,
      "severity": "should",
      "rule_id": "promote",
      "problem": "`Triple` and `triple()` repeat word_invariants.rs:17-39 almost exactly. Changing the shape of a generated triple now takes edits in two test files. The brief kept tests/texts/ read-only, so the implementer could not share them.",
      "fix": "Have the orchestrator move `Triple` and `triple(max_lines, max_edits)` into tests/texts/mod.rs for word_invariants.rs and counts.rs, then drop the `#[expect(dead_code)]`."
    },
    {
      "file": "crates/merge-core/src/text.rs",
      "line": 1,
      "severity": "should",
      "problem": "plan §2 #105 still calls the UTF-8 step 'the merge window's `session/decode.rs` rule', but that file now only maps `decode_texts`. Neither the deviations nor the design's docs-keeper list (design:250-262) includes this row, so the stale pointer stays.",
      "fix": "Add to the docs-keeper list (orchestrator, DR5): in plan §2 #105, change '`session/decode.rs` rule' to 'merge-core `text.rs` `decode_texts` rule'."
    },
    {
      "file": "crates/merge-core/src/lib.rs",
      "line": 1,
      "severity": "nit",
      "rule_id": "CP3",
      "problem": "The crate line still reads 'Pure diff model: three-way chunks…, two-way differences…', but the crate now also decides which bytes are shown as text. A reader would not guess the binary/UTF-8 rule lives here. Nothing else gets harder.",
      "fix": "Extend the `//!` line, e.g. '…and the rule for which bytes are shown as text.'"
    }
  ]
}
