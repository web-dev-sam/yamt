# MrConflictCountsCore

Agent output (`agent://MrConflictCountsCore`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-07T11-28-34-760Z_01a25043-41c8-70d7-9791-3f127c29f649/MrConflictCountsCore.md), collected 2026-12-07T12:10:41.088Z.

{
  "summary": "merge-core now owns the text rule: `WhyNotText`, `is_binary`, `decode_texts` (text.rs). These were moved from session and the checks run in the same order. It also has `LineCounts`/`line_counts` (count.rs), the design's §2.1 table as an exhaustive match where every sum saturates. Both are re-exported from lib.rs. session's `decode_sides` now calls `decode_texts` and maps each `WhyNotText` to its `UnsupportedReason`. It re-exports `MAX_TEXT_BYTES` and `is_binary` as pub(crate), so the other session files compile unchanged. `tests/counts.rs` holds 4 proptest properties.",
  "files_changed": [
    "crates/merge-core/src/lib.rs",
    "crates/merge-core/src/text.rs",
    "crates/merge-core/src/count.rs",
    "crates/merge-core/tests/counts.rs",
    "crates/merge-core/AGENTS.md",
    "crates/session/src/decode.rs",
    "crates/session/AGENTS.md"
  ],
  "tests_added": [
    {
      "name": "text::tests::nul_after_the_probe_window_is_still_text + a_side_of_exactly_the_size_limit_… + each_check_runs_across_all_sides_…",
      "proves": "Moved from session and run over decode_texts: the probe boundary, the size boundary, and the order of the checks across all sides"
    },
    {
      "name": "text::tests::decoded_texts_keep_the_order_of_the_sides",
      "proves": "decode_texts returns base, local, remote in their input order"
    },
    {
      "name": "count::tests::a_local_change_…, a_remote_change_…, a_change_both_sides_made_…, a_conflict_counts_…",
      "proves": "Each ChunkKind row of the §2.1 table, using hand-built chunks"
    },
    {
      "name": "count::tests::counts_sum_over_every_chunk",
      "proves": "Counts add up across mixed chunks"
    },
    {
      "name": "count::tests::every_sum_saturates_at_the_largest_count",
      "proves": "added, deleted and conflicting each saturate at u32::MAX, including local+remote inside one conflict"
    },
    {
      "name": "counts::counts_do_not_depend_on_which_side_is_local",
      "proves": "Swapping local and remote gives equal LineCounts"
    },
    {
      "name": "counts::unchanged_sides_count_nothing",
      "proves": "Three equal sides give all zeros"
    },
    {
      "name": "counts::equal_sides_have_no_conflict_lines",
      "proves": "local == remote gives conflicting == 0"
    },
    {
      "name": "counts::without_conflicts_added_minus_deleted_is_the_line_delta",
      "proves": "On conflict-free triples, added − deleted equals the line count of apply_non_conflicting minus base's line count"
    },
    {
      "name": "decode::tests::each_reason_bytes_are_not_text_maps_to_its_unsupported_reason",
      "proves": "Binary→Binary, TooLarge→TooLarge, NonUtf8→NonUtf8 through decode_sides"
    }
  ],
  "smoke_evidence": [
    {
      "command": "env -u GIT_CONFIG_PARAMETERS -u GIT_CONFIG_COUNT GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1 XDG_CONFIG_HOME=/nonexistent cargo nextest run -p yamt-merge-core -p yamt-session",
      "observed": "Summary [   5.852s] 323 tests run: 323 passed, 1 skipped"
    },
    {
      "command": "cargo clippy -p yamt-merge-core -p yamt-session --all-targets -- -D warnings",
      "observed": "Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.57s (no warnings or errors)"
    },
    {
      "command": "cargo fmt --check",
      "observed": "no output, exit 0"
    },
    {
      "command": "just arch-check",
      "observed": "scripts/arch-check.sh\narch-check: ok"
    },
    {
      "command": "just bindings-check",
      "observed": "diff -u frontend/src/ipc/bindings.ts target/bindings-check.ts — the diff printed nothing (no difference)"
    },
    {
      "command": "just mutants HEAD",
      "observed": "Found 12 mutants to test; 12 mutants tested in 35s: 8 caught, 4 unviable; mutants: no TypeScript changes since HEAD"
    }
  ],
  "mutation": {
    "command": "just mutants HEAD: 12 mutants, 8 caught, 4 unviable, 0 missed (text.rs, count.rs, decode.rs)",
    "survivors": []
  },
  "acceptance_not_run": [],
  "deviations_from_brief": [
    "tests/counts.rs: the `without_conflicts_…` property runs on a conflict-free generator (one side edited, both sides the same edit, or two edits separated by three marker lines) and keeps a prop_assume as a guard. With freely edited triples, the assume hit proptest's 1024 global rejects.",
    "tests/counts.rs: `#[expect(dead_code, reason)]` on `mod texts;`, because this test crate does not use the shared `content` helper. The generators are unchanged.",
    "text.rs: the `is_binary` doc puts `FIRST_FEW_BYTES` in backticks (clippy doc_markdown). `WhyNotText` variants have one-line `///` docs for missing_docs.",
    "crates/session/AGENTS.md: the phrase was replaced with a literal `sd -F` substitution because the line is ~10k characters. New text: “owns EOL detection and maps merge-core's text rule (`decode_texts`, binary, too large, UTF-8) to `UnsupportedReason` (`decode.rs`)”.",
    "Docs keeper, tree.md: list `crates/merge-core/src/text.rs` (is_binary, decode_texts, WhyNotText: the text rule) and `crates/merge-core/src/count.rs` (LineCounts, line_counts: the conflict hover's count).",
    "Docs keeper, architecture §3.1/§3.3 and RK6: the binary/too-large/UTF-8 rule now lives in merge-core `decode_texts`. session `decode_sides` maps it to `UnsupportedReason`, and the conflict count shares it."
  ],
  "open_risks": [
    {
      "location": "crates/merge-core/tests/counts.rs:63-67",
      "risk": "The both_apart case relies on DEFAULT_GAP = 1 and on three separator lines keeping the two edits in separate chunks. If DEFAULT_GAP grows, they may join into a conflict; the guard then rejects those cases, and with enough rejects the test aborts instead of passing silently."
    }
  ]
}
