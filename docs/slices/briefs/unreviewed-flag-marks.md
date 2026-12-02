# Slice unreviewed-flag-marks — `yamt_reviewed::unreviewed_paths` (read-only) and the reviewed rule made exhaustive

Feature "Unreviewed flag" slice 1 of 3 (runs in parallel with `unreviewed-flag-lookup`). Request:
`docs/slices/request-unreviewed-flag.md` rules 2–4. Design: `docs/slices/briefs/unreviewed-flag-design.md` option A,
§0 "Reading marks without writing", §1.1, "The rule in two languages, enforced". Plan rows: #195, #201, #204.

Facts (given):

- `ReviewedStore::open` computes the folder `reviewed_dir.join(range.repo_key()?).join(review.folder_name())`, then
  (folder present) `prune_unlisted_marks` — under `lock`, rewrites `reviewed.json` when a mark is dropped and sweeps
  `texts/` — then `classified` (`crates/reviewed/src/store.rs:29-50,163-186`). `lock` creates the folder and a `lock`
  file (`crates/reviewed/src/stored.rs:170-183`).
- `read_reviewed(folder, review)` takes no lock; a missing file (or folder) is no marks; newer → `NewerFormat`, broken
  → `Broken` (`stored.rs:185-221`). Every write is temp + rename (`stored.rs:282`), so a lock-free read sees one whole
  file.
- `classified(range, marks) -> Result<Vec<Option<Marked>>>`: one slot per `range.entries()` entry, in order; `Reviewed`
  while the stored right `(id, kind)` equals today's, else `ChangedSinceReview` (`store.rs:188-209`); it never looks
  at marks on unlisted paths, so pruning first changes nothing it answers.
- `Range::entries()` is `RangeStart.files`' array (`crates/range/src/open.rs:90-98,143-146`); an entry's `path` is the
  new path, the old one for a deleted file (`crates/range/src/lib.rs:61`).
- `isReviewed(marks, file)` is `marks.get(file) === "reviewed"` (`frontend/src/ui/rangeReviewed.ts:53-55`);
  `ReviewMarks` maps `RangeFileId` → the generated `ReviewMark` (`"reviewed" | "changedSinceReview"`).
- Workspace lints deny `clippy::wildcard_enum_match_arm` (`docs/architecture.md` §7); oxlint runs the type-aware
  `switch-exhaustiveness-check` (§7 Frontend).

## Target

Owned: `crates/reviewed/**` (incl. `AGENTS.md`), `frontend/src/ui/rangeReviewed.ts`, `frontend/src/ui/rangeReviewed.test.ts`.

Read-only: everything else.

Non-goals: the CLI (`unreviewed-flag-cli`); GitLab lookup (`unreviewed-flag-lookup`); any change to what `open`,
`mark`, `unmark` or `since_review` do; the window's behaviour (the TS change is a refactor with identical results).

## Contract (fixed; you may add, never change)

```rust
// crates/reviewed/src/store.rs, re-exported from lib.rs as `pub use crate::store::{ReviewedStore, unreviewed_paths};`
/// Plan §2 #201/#204's list: the path of every file `range` lists, in `Range::entries` order (the window's
/// `RangeStart.files`), whose mark is not `Reviewed` — no mark, or `ChangedSinceReview` as `ReviewedStore::open`
/// classifies it. Reads `reviewed.json` without the lock and writes nothing: no folder or no file answers every listed
/// path and creates nothing; `NewerFormat` and `Broken` are refused as `open` refuses them.
pub fn unreviewed_paths(reviewed_dir: &Path, review: &ReviewOf, range: &Range) -> Result<Vec<String>>;
```

- The decision "is this mark reviewed" is a `match` on `Option<ReviewMark>` (or on the slot) naming every variant and
  `None`, no wildcard arm. `open` and `unreviewed_paths` share the folder computation (one private fn) and `classified`.
- `isReviewed(marks: ReviewMarks, file: RangeFileId): boolean` keeps its signature and results; its body becomes a
  `switch` over `marks.get(file)` (`ReviewMark | undefined`) with a `never`-typed default, so a variant added to the
  generated `ReviewMark` fails `pnpm -C frontend typecheck`.

## Change

1. `store.rs`: extract the folder computation from `open` into a private fn; add `unreviewed_paths` = folder →
   `read_reviewed` (no `lock`, no `prune_unlisted_marks`, no `fs::exists` write path) → `classified` → paths of the
   slots that are `None` or `ChangedSinceReview`. `lib.rs` re-export.
2. `tests/reviewed.rs` (or a new `tests/unreviewed.rs` beside it, using `tests/fixture`): the tests below.
3. `rangeReviewed.ts`: `isReviewed` as an exhaustive `switch`; `rangeReviewed.test.ts`: one table test over the three
   cases if none exists.
4. `crates/reviewed/AGENTS.md`: `unreviewed_paths` in `store.rs`'s description (read-only, lock-free, list order, the
   rule's TS twin `rangeReviewed.ts` `isReviewed`).

## Acceptance

- Tests (names are the bugs they catch):
  - `unreviewed_paths_are_the_unmarked_and_changed_files_in_list_order` — mark some files through `ReviewedStore`,
    move the right side of one marked file (new commit), reopen the range: the answer is exactly the unmarked and the
    changed paths, in `range.entries()` order.
  - `unreviewed_paths_without_a_marks_folder_are_every_listed_path_and_create_nothing` — the review's folder does not
    exist before or after.
  - `unreviewed_paths_leave_the_marks_folder_byte_for_byte` — a `reviewed.json` with a mark on a path the range no
    longer lists and a `texts/` file no mark keeps: after the call every file's bytes and the folder's entries are as
    before (no `lock` file created when none was there).
  - `unreviewed_paths_do_not_wait_for_a_window_s_lock` — the folder's `lock` file held with `std::fs::File::lock` by
    the test: the call returns (same answer).
  - `unreviewed_paths_refuse_a_newer_or_broken_file_by_name` — `NewerFormat`, `Broken`; the file untouched.
  - `rangeReviewed.test.ts`: `isReviewed` is true only for `"reviewed"` (unmarked and `"changedSinceReview"` false).
- Commands: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test -p yamt-reviewed`, `pnpm -C frontend typecheck`, `pnpm -C frontend test rangeReviewed`,
  `pnpm -C frontend lint`, `just arch-check`, `just mutants HEAD`.

## Skills

`skill://rust-conventions`, `skill://ts-conventions`, `skill://risk-register` (RK79), `skill://verification`.
