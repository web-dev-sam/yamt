# Slice mr-copy-branch-rust — the list row carries its source branch name

Feature "copy source branch" build 1 of 2; then the orchestrator runs `just bindings`; then `mr-copy-branch-web`.
Request: `docs/slices/request-mr-copy-branch.md` (read it whole); rules 1 and 5 are this slice's. Vision: one source of
truth — the name rides the list answer the row is built from, never a second call.

Facts (given):

- The list query: `crates/merge-requests/src/query.rs` `list_query` (lines ~70-102; its doc comment states the
  complexity 172 of 250 measured on 2026-11-04); its test `crates/merge-requests/src/query/tests.rs`.
- The list node: `crates/merge-requests/src/page.rs` `struct Node` (~100-123, already has `target_branch: String`),
  the row built at ~215-237; `MergeRequestRow` `crates/merge-requests/src/row.rs` ~195-240; rows also built in
  `crates/merge-requests/src/list.rs` (~174) and `crates/merge-requests/src/page/tests.rs`.
- GitLab's `MergeRequest.sourceBranch` is `String!` (non-null), the bare branch name in the source project (a fork's
  branch name for a fork).
- The fake glab answers a list page from `tests/glab/<scenario>/graphql-page-<n>.json`; every page file with
  `"targetBranch"` (15 files: `grep -rl '"targetBranch"' tests/glab | grep page`) is a list answer.

## Target

**Owned:** `crates/merge-requests/src/row.rs`, `crates/merge-requests/src/page.rs`,
`crates/merge-requests/src/page/tests.rs`, `crates/merge-requests/src/list.rs`, `crates/merge-requests/src/query.rs`,
`crates/merge-requests/src/query/tests.rs`, `crates/merge-requests/tests/**`, `crates/merge-requests/AGENTS.md`,
`tests/glab/**/graphql-page-*.json`, `tests/glab/README.md`.

**Read-only:** everything else. `frontend/src/ipc/bindings.ts` is generated: the orchestrator runs `just bindings`
after your patch; do not run it into the patch.

## Contract

- `MergeRequestRow` gains `pub source_branch: String` (doc: "Its source branch's name as GitLab sends it, a fork's
  included."), placed beside `from_fork`. Serialized `sourceBranch` (camelCase, as the struct already does).
- The list query asks `sourceBranch` next to `targetBranch`; `Node` reads it as `source_branch: String`. A node without
  it fails the page as a missing `targetBranch` does today (no default, no `Option`).
- `list_query`'s doc comment keeps its measured number and date and says one scalar field was added since; do not
  claim a new measurement.
- Every list page answer in `tests/glab` gains a `sourceBranch` per node: distinct, realistic names (e.g.
  `feature/login-form`); a fork node (if the scenario has one) gets a bare name too. Names a test or recipe already
  depends on elsewhere (a details or branches answer for the same iid) match those answers.

## Acceptance

- A test proves a list node's `sourceBranch` reaches the row unchanged, fork node included; the query test names the
  field.
- `cargo test -p yamt-merge-requests` (or the crate's package name), `cargo clippy` for the crate, `cargo fmt --check`
  clean; `just mutants HEAD` for the patch.

## Skills

`skill://rust-conventions`, `skill://ipc-contract`, `skill://verification`.
