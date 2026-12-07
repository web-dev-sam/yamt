# Slice MrConflictCountsCore — merge-core's text rule and line counts (merge-core, session)

Feature: conflict numbers on the conflict icon's hover (request `docs/slices/request-mr-list-fixes.md` part C;
design `docs/slices/briefs/mr-conflict-counts-design.md` option A, §2.1, §2.2, decisions 1, 3, 4). First slice:
`MrConflictCountsCheck` compiles against this one's Contract and starts once it has landed.

## Target

Owned: `crates/merge-core/src/lib.rs`, `crates/merge-core/src/text.rs` (new), `crates/merge-core/src/count.rs`
(new), `crates/merge-core/tests/counts.rs` (new), `crates/merge-core/AGENTS.md`, `crates/session/src/decode.rs`,
`crates/session/AGENTS.md`.

Read-only: everything else — `crates/merge-core/src/compute.rs`, `chunk.rs`, `apply.rs`, `tests/texts/**` (reuse
the line-text generators; do not change them), `crates/session/src/{open,merge_data,sides,start}.rs` (they keep
importing `crate::decode::{is_binary, MAX_TEXT_BYTES}`, which must keep resolving), every `Cargo.toml` (merge-core
already has `serde`, `specta`, `proptest`), `docs/**` and `.omp/skills/**` (put the lines architecture §3.1/§3.3,
`tree.md` and RK6 need in `deviations_from_brief`; the design's "Shared edits" lists them).

Non-goals: any caller of `line_counts` (slice 2); changing `compute_chunks`, `Options`, `DEFAULT_GAP` or the window's
behaviour; session's other one-side text checks (`merge_data.rs` `disk_text`, `sides.rs` `describe_blob`) beyond
their import of `is_binary`.

## Contract

Sourced facts, given: the window's call is `compute_chunks(base, local, remote, &Options::default())`
(`crates/session/src/merge_data.rs:83`), the middle starting as base, a chunk's middle range = its base range
(`:88-91`); the toolbar counts an open non-`Conflict` chunk as one change and a `Conflict` as one conflict
(`frontend/src/editor/internal/status.ts:77-82`); a chunk's centre tone reads the remote side for `RemoteOnly`, else
the local side (`frontend/src/editor/internal/tone.ts:18-30`). Today's text rule: `crates/session/src/decode.rs:5-44`
(binary across all sides first — a NUL in the first 8,000 bytes, git's `FIRST_FEW_BYTES` —, then any side over
`MAX_TEXT_BYTES`, then UTF-8 per side) and its tests `:75-118`.

Fixed (add-only) — `crates/merge-core`, re-exported from `lib.rs`:

```rust
// text.rs
/// Why bytes are not shown as text (risk RK6): the merge window's rule, which the conflict count shares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WhyNotText { Binary, TooLarge, NonUtf8 }

/// git's binary heuristic: a NUL within the first 8000 bytes (xdiff-interface.c FIRST_FEW_BYTES).
pub fn is_binary(bytes: &[u8]) -> bool;

/// Three sides as texts: `Binary` when any side is, else `TooLarge` when any is over `MAX_TEXT_BYTES`, else
/// `NonUtf8` when any is not UTF-8. The order of the sides is kept.
pub fn decode_texts(sides: [Vec<u8>; 3]) -> Result<[String; 3], WhyNotText>;

// count.rs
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

/// The design's §2.1 table over `chunks`; every sum saturates at `u32::MAX`.
pub fn line_counts(chunks: &[Chunk]) -> LineCounts;
```

`MAX_TEXT_BYTES` stays where it is (`lib.rs:25-26`) and keeps its meaning. The rule, per chunk:

| kind         | added        | deleted    | conflicting              |
| ------------ | ------------ | ---------- | ------------------------ |
| `LocalOnly`  | `local.len`  | `base.len` | —                        |
| `RemoteOnly` | `remote.len` | `base.len` | —                        |
| `BothSame`   | `local.len`  | `base.len` | —                        |
| `Conflict`   | —            | —          | `local.len + remote.len` |

An exhaustive `match` on `ChunkKind`, no wildcard (principles §1).

Fixed — `crates/session/src/decode.rs`: `decode_sides(sides) -> Result<[String; 3], UnsupportedReason>` keeps its
signature and behaviour: `yamt_merge_core::decode_texts(sides)` with an exhaustive map `WhyNotText::Binary →
UnsupportedReason::Binary`, `TooLarge → TooLarge`, `NonUtf8 → NonUtf8`. Its local `is_binary` and `BINARY_PROBE_LEN`
go; `pub(crate) use yamt_merge_core::{MAX_TEXT_BYTES, is_binary};` so the other session files compile unchanged.

## Change

1. `text.rs`: `is_binary`, `WhyNotText`, `decode_texts` moved from session (same order of checks); the tests
   `nul_after_the_probe_window_is_still_text`, `a_side_of_exactly_the_size_limit_decodes_and_one_byte_more_is_too_large`,
   `each_check_runs_across_all_sides_binary_then_too_large_then_non_utf8` move here as unit tests over
   `decode_texts`.
2. `count.rs`: `LineCounts`, `line_counts`; unit tests in-file, one per kind with hand-built chunks, and the
   saturation at `u32::MAX`.
3. `tests/counts.rs`: proptest properties over `compute_chunks(…, &Options::default())` with the generators of
   `tests/texts/` (as `tests/compare.rs` uses them):
   - `counts_do_not_depend_on_which_side_is_local` — swapping local and remote gives equal `LineCounts` (the check
     merges target-first, Resolve source-first: design §1 "Direction");
   - `unchanged_sides_count_nothing` — `local == base == remote` → all zero;
   - `equal_sides_have_no_conflict_lines` — `local == remote` → `conflicting == 0`;
   - `without_conflicts_added_minus_deleted_is_the_line_delta` — no `Conflict` chunk → `added − deleted` equals
     the line count of `apply_non_conflicting(base, local, remote, &chunks)` minus base's (as `i64`).
4. `lib.rs`: `mod text; mod count;`, the re-exports, `missing_docs` satisfied. `AGENTS.md`: one sentence each
   (the text rule shared with the count; `line_counts` is the count of the hover).
5. `crates/session/src/decode.rs`: the map above; keep one test that each `WhyNotText` maps to its
   `UnsupportedReason` (the moved tests' coverage stays in merge-core). `crates/session/AGENTS.md`: "owns decode
   (UTF-8, EOL, binary)" → it owns EOL and maps merge-core's text rule.

## Acceptance

- `cargo nextest run -p yamt-merge-core -p yamt-session` (the justfile's hermetic prefix): the moved and new tests
  pass; paste the summary line.
- `cargo clippy -p yamt-merge-core -p yamt-session --all-targets -- -D warnings`, `cargo fmt --check`, `just
  arch-check` (merge-core still has no `std::fs`/`std::process`/`serde_json`): paste the summary lines.
- `just bindings-check`: no diff expected (nothing references `LineCounts` yet); paste.
- `just mutants HEAD` in your workspace (SP11): survivors on `text.rs`, `count.rs` and `decode.rs` killed or kept
  with a reason.

## Skills

`skill://rust-conventions`, `skill://risk-register` (RK6), `skill://verification`.
