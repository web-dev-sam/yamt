# Slice unreviewed-flag-lookup — a merge request's changes found without the pair lock

Feature "Unreviewed flag" slice 2 of 3 (runs in parallel with `unreviewed-flag-marks`). Request:
`docs/slices/request-unreviewed-flag.md` rules 1–3. Design: `docs/slices/briefs/unreviewed-flag-design.md` option A,
§0 "Finding the merge request's changes", §1.2. Plan rows: #132, #195, #199.

Facts (given):

- `prepare_open(repository, glab, iid, range_dir) -> Result<RangeToOpen, OpenReply>`: `GlabMissing` without glab;
  `logged_in_project`'s `full_path`; `open_diff` (details over GraphQL: `NotOpen`, `Preparing`, refusals);
  `fetch_unless_local`; `spec = "<base>..<head>"`; `resolved(root, &spec)` (`MissingCommit` for an unknown name);
  `require_not_shown(range_dir, &resolved)` — the pair lock tried, held → `AlreadyOpen`; then `RangeToOpen { root:
  resolved.root(), spec, project: full_path, iid, names }` (`crates/merge-requests/src/open.rs:66-91,199-217`).
- `RangeToOpen` (`crates/merge-requests/src/lib.rs:202-215`); `yamt_range::Resolved` has no `Clone`
  (`crates/range/src/open.rs:17-23`); `Resolved::list(self)` lists (`open.rs:76-85`).
- Tests: `Setup` over `scripts/range-repo.sh` with the fake glab on `tests/glab/merge-requests`
  (`crates/merge-requests/tests/open.rs:27-97`); `a_range_another_window_shows_is_already_open` holds
  `PairLock::take` on `MERGE_BASE..FEATURE` (`tests/open.rs:201-211`); !12 = `531ea52..9c1ba3f`, local; !13 fetched.

## Target

Owned: `crates/merge-requests/src/open.rs`, `crates/merge-requests/src/lib.rs`, `crates/merge-requests/tests/open.rs`,
`crates/merge-requests/AGENTS.md`.

Read-only: everything else.

Non-goals: any change to `prepare_open`'s signature or answers; the CLI (`unreviewed-flag-cli`); the page.

## Contract (fixed; you may add, never change)

```rust
// crates/merge-requests/src/lib.rs (pub use open::{merge_request_changes, prepare_open};)
/// A merge request's changes as GitLab has them now, their commits in the repository: what a new window is given,
/// and the range resolved for listing.
pub struct MergeRequestChanges {
    pub to_open: RangeToOpen,
    pub resolved: yamt_range::Resolved,
}

// crates/merge-requests/src/open.rs
/// Merge request `iid`'s changes: the logged-in project, GitLab's current diff refs, the commits fetched when the
/// repository lacks them, the range resolved. Takes no lock (no `range_dir`): a window showing the range does not
/// stop it.
pub fn merge_request_changes(
    repository: &GitLabRepository,
    glab: Option<&Glab>,
    iid: MergeRequestIid,
) -> Result<MergeRequestChanges, OpenReply>;

/// Unchanged signature and answers: `merge_request_changes`, then the pair's lock tried (`AlreadyOpen`).
pub fn prepare_open(repository: &GitLabRepository, glab: Option<&Glab>, iid: MergeRequestIid, range_dir: &Path)
    -> Result<RangeToOpen, OpenReply>;
```

## Change

1. `open.rs`: move `prepare_open`'s body up to `resolved(..)` into `merge_request_changes`; `prepare_open` calls it, then
   `require_not_shown(range_dir, &changes.resolved)?`, then `Ok(changes.to_open)`. `lib.rs`: the struct, the re-export.
2. `tests/open.rs`: the tests below; every existing test still passes unchanged.
3. `AGENTS.md`: `merge_request_changes` and `MergeRequestChanges` in `open.rs`'s description (no lock by type; the
   terminal's `--diff=!<iid> --unreviewed` reads through it).

## Acceptance

- Tests:
  - `the_changes_of_a_merge_request_another_window_shows_are_found_without_its_lock` — `PairLock` held on
    `MERGE_BASE..FEATURE`: `merge_request_changes(12)` answers `to_open` with that spec, project `taskboard/taskboard`,
    iid 12 and !12's names, while `prepare_open(12)` answers `AlreadyOpen`; the lock is still held after (dropping it
    lets `prepare_open` succeed).
  - `the_changes_list_what_the_opened_window_lists` — `changes.resolved.list()`'s entries equal
    `Resolved::resolve(&to_open.root, &RangeSpec::parse(&to_open.spec)).list()`'s.
  - `the_changes_of_a_merge_request_whose_head_is_only_on_gitlab_are_fetched_without_a_ref` — !13 through
    `merge_request_changes`: the head commit is present after, `untouched()` holds, no `FETCH_HEAD` (RK40).
- Commands: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test -p yamt-merge-requests`, `just arch-check`, `just mutants HEAD`.

## Skills

`skill://rust-conventions`, `skill://risk-register` (RK40, RK42), `skill://verification`.
