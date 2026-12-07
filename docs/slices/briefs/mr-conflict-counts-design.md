# Conflict numbers on the conflict icon's hover — design

Request: `docs/slices/request-mr-list-fixes.md` part C (rules 1–4 and the owner's answers of 2026-12-07). Proposed
plan §2 #208. Designer: `MrConflictCountsDesign`, 2026-12-07. Recommended: option A, slices
`mr-conflict-counts-core.md` → `mr-conflict-counts-check.md` → (orchestrator: `just bindings`) →
`mr-conflict-counts-web.md` → `mr-conflict-counts-verify.md`.

## 1. What exists (facts, sourced)

| question                                        | answer                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 | source                                                                                                                                                                                                                           |
| ----------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| What Resolve merges                             | Fetches the source branch and the target into `refs/remotes/<remote>/`, checks the **source** branch out at its fetched tip and runs `git merge --no-ff --no-commit <remote>/<target>`: **ours (stage 2) = the merge request's branch, theirs (stage 3) = its target**. The working tree's `.gitattributes` are the source branch's.                                                                                                                                                                                                   | `crates/local-merge/src/start.rs:72-75` (fetch, `source`, `goal`), `:171` (`checkout_branch_at(branch, source)`), `:187-189` (`merge_no_commit(<remote>/<target>)`); plan §2 #139                                                |
| What the local check merges                     | `merge-tree --write-tree <target tip> <diffHeadSha>`: **first = target**, attributes from the target's tree (`attr.tree`). Commits: the target tip `ls-remote` advertises and GitLab's `diffHeadSha` (= the source tip unless a push is in flight, which the check skips)                                                                                                                                                                                                                                                              | `crates/merge-requests/src/check.rs:306-309`, `:199-206`; `crates/gitio/src/merge_tree.rs:40-54`                                                                                                                                 |
| What the check learns and sends                 | `MergeOutcome { Clean, Conflicts }` only (stdout thrown away); a row goes to the window only when its readiness changes; the run's memory `MergedPairs` is `(target, source) → MergeOutcome`                                                                                                                                                                                                                                                                                                                                           | `merge_tree.rs:24-28, 57-65`; `check.rs:43-45, 328-336`                                                                                                                                                                          |
| The check's limits                              | `MERGE_TIMEOUT` 10 s per merge, `MERGES_AT_ONCE` 2, `MERGE_PHASE_LIMIT` 60 s (no merge starts after), `REMOTE_REFS_TIMEOUT` 20 s; `merge_tree` refuses lazy fetches (`GIT_NO_LAZY_FETCH`)                                                                                                                                                                                                                                                                                                                                              | `check.rs:17-20`; `merge_tree.rs:53`, `objects.rs:58-62`                                                                                                                                                                         |
| What `merge-tree --write-tree` prints           | With conflicts (exit 1): the tree id, then the **conflicted file info**, `%06o %s %d\t<path>` per stage (`ls-files -u`'s format), NUL-terminated with `-z`, then the messages unless `--no-messages`; "the higher order stages that would be written to the index" by `git merge`. `-z` and `--[no-]messages` exist since git 2.38.0, the check's minimum                                                                                                                                                                              | git v2.38.0 `builtin/merge-tree.c:445-471`; git-merge-tree(1) 2.38.0 "OPTIONS", "OUTPUT", "USAGE NOTES"                                                                                                                          |
| What the merge window loads per conflicted file | The unmerged stages (`ls-files -u`), grouped by path; a submodule or link stage → unsupported; both sides deleted → unsupported; a deleted side's text = base; bytes decoded by `decode_sides` (binary across all sides first — NUL in the first 8,000 bytes —, then > `MAX_TEXT_BYTES` 8 MiB, then UTF-8; a non-UTF-8 path → unsupported); then `compute_chunks(base, local, remote, &Options::default())`, the middle starting as base. For a merge, local = ours (git's theirs is on the left only for a rebase replaying a commit) | `crates/session/src/open.rs:39-47, 174-229`; `decode.rs:5-44`; `merge_data.rs:74-112`; architecture §3.3 (l. 396-404)                                                                                                            |
| What the merge window counts                    | Chunks, not lines: the toolbar's "3 changes · 1 conflict" (`summarize`: an open non-`Conflict` chunk is one change, a `Conflict` one conflict). No line count exists in the merge window. A chunk's centre tone reads the remote side for `RemoteOnly`, else the local side, against `middle.len` (= the base length at open)                                                                                                                                                                                                          | `frontend/src/editor/internal/status.ts:77-82`; `ui/summaryLabel.ts:18-33`; `editor/internal/tone.ts:18-30`; `merge_data.rs:88-91`                                                                                               |
| `compute_chunks`                                | Two histogram diffs against base, hunks swept into regions in base order (gap 1; two insertions at one base line always merge), each side's range mapped through its own edit script; kind `LocalOnly`/`RemoteOnly`/`BothSame`/`Conflict`. Symmetric in local and remote by construction                                                                                                                                                                                                                                               | architecture §3.1 l. 188-203                                                                                                                                                                                                     |
| Costs                                           | One merge ≈ 10 ms, ≈ 41 MB (1,466-file repository); `compare` of two 8 MiB texts 0.10 s with 50 scattered edits, 1.0 s with every line different (release)                                                                                                                                                                                                                                                                                                                                                                             | `docs/slices/briefs/local-conflicts-design.md` §1 "Cost of one merge"; architecture §3.1 l. 252-253                                                                                                                              |
| How readiness reaches the hover                 | `Readiness::Conflicts { also }` (IPC, `row.rs:64-88`) → `CheckedRow` on the load's channel → `mergeRequests/internal/readiness.ts` `readinessText` ("Has conflicts" / "Has conflicts. Also blocked: …") → `ui/MergeRequestReadiness.vue` `v-tooltip` and `aria-label`; the tooltip keeps line breaks (`whitespace-pre-wrap`)                                                                                                                                                                                                           | `readiness.ts:24-30, 73-94`; `MergeRequestReadiness.vue:27-33`; `ui/tooltip.ts:10`; `people.ts:83` (a "\n"-joined tooltip already)                                                                                               |
| The page's size words                           | `sizeTitle` "120 lines added, 40 removed in 6 files"                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   | `mergeRequests/internal/size.ts:25-28`                                                                                                                                                                                           |
| Blob reads and partial clones                   | `Repo::blob_reader` and `blob_sizes` may fetch a blob a partial clone lacks (a test pins it for the merge window); `merge-tree` fails instead. A modify/delete conflict's stage blobs need not have been read by `merge-tree` `[INFERENCE]`, so a count may meet a blob the clone lacks                                                                                                                                                                                                                                                | `crates/gitio/src/repo.rs:153-155`, `blob.rs:15-18`; `gitio/tests/local_check.rs` `blob_sizes_of_a_partial_clone_still_fetches_a_blob_it_lacks`, `merge_tree_of_a_partial_clone_fails_on_a_blob_it_lacks_instead_of_fetching_it` |
| Risk rows touched                               | RK52 (the check writes nothing, waits on nothing; its detector lists the check's git calls), RK6 (the text rule; its detector names `session` `decode.rs`)                                                                                                                                                                                                                                                                                                                                                                             | `.omp/skills/risk-register/SKILL.md:66, 20`                                                                                                                                                                                      |

**Direction.** Resolve and the check merge the same two commits (target tip, source tip) in opposite orders. The
stages are the same blobs with 2 and 3 swapped, and the paths the same `[INFERENCE]` (ort's result does not depend
on which side is "ours" for content; rename placement is decided per side). `compute_chunks` and the counting rule
below are symmetric in local and remote, so the counts do not depend on the order — the core slice pins that with a
property test, and the check slice pins the whole chain (commits, stages, paths, window load) against Resolve and
the merge window themselves (§2.4). The check keeps its order: rule 4 keeps "which rows the local check merges", and
its readiness answers GitLab's question (target first).

Known differences, accepted: the attributes (`attr.tree` = target vs the source's working tree, plan #149's risk
2), a recorded `rerere` resolution (the window shows it as remembered, the hover still counts its conflict), and a
target that moves between the load and the click (the next load counts again). Each changes the numbers only when the
repository's own setup or history changes under the user `[INFERENCE]`.

## 2. What every option shares

### 2.1 The counting rule (one rule, merge-core; vision 2)

Counted over **git's conflicted files only** — the files the window Resolve opens lists; files that merged cleanly
never reach it. Per file, over `compute_chunks(base, local, remote, &Options::default())`, the window's own call:

| chunk kind   | added                                        | deleted    | conflicting                                                                                    |
| ------------ | -------------------------------------------- | ---------- | ---------------------------------------------------------------------------------------------- |
| `LocalOnly`  | `local.len`                                  | `base.len` | —                                                                                              |
| `RemoteOnly` | `remote.len`                                 | `base.len` | —                                                                                              |
| `BothSame`   | `local.len` (once: one change in the window) | `base.len` | —                                                                                              |
| `Conflict`   | —                                            | —          | `local.len + remote.len` (owner: "every line inside a conflict block, both versions together") |

The split is the toolbar's (`summarize`: changes vs conflicts); a change's side is the centre tone's (`tone.ts`
`sideOf`); its deleted lines are its middle range at open (= base). A chunk is the window's unit: a region that
absorbed an unchanged line between two hunks (gap 1) counts that line as one added and one deleted, as the window
tints it. Sums saturate at `u32::MAX`.

A file the window cannot show as text — a link or submodule stage, both sides deleted, a path that is not UTF-8, a
side that is binary, over 8 MiB or not UTF-8 — is listed among the paths, counted in `notText`, and adds no lines.
A one-side-deleted file counts as the window shows it: the deleted side's text is base, so its changes are one-sided.

The text rule (binary probe, size, UTF-8, in that order across all sides) moves from `session/src/decode.rs` to
merge-core beside `MAX_TEXT_BYTES`; session maps its result onto `UnsupportedReason` (vision 2: one rule for the
window and the count).

### 2.2 Data structures (`skill://principles` §3)

```rust
// yamt-merge-core (pure; crosses the IPC as it is, plan #25)
pub enum WhyNotText { Binary, TooLarge, NonUtf8 }
pub fn is_binary(bytes: &[u8]) -> bool;
pub fn decode_texts(sides: [Vec<u8>; 3]) -> Result<[String; 3], WhyNotText>;
#[derive(Serialize, Type)] pub struct LineCounts { pub added: u32, pub deleted: u32, pub conflicting: u32 }
pub fn line_counts(chunks: &[Chunk]) -> LineCounts;

// yamt-gitio
pub enum MergeOutcome { Clean, Conflicts { stages: Vec<StageEntry> } }   // payload added; no longer Copy/Hash
impl StageEntry { pub fn is_regular_file(&self) -> bool }                  // mode type bits 0o100000
impl Repo { pub fn local_blob_sizes(&self, ids: &[Oid]) -> Result<Vec<Option<u64>>>;  // never fetches
            pub fn local_blob_reader(&self) -> Result<BlobReader>; }                      // never fetches

// yamt-merge-requests — IPC
pub enum Readiness { …, Conflicts { also: Vec<BlockedReason>, count: ConflictCount }, … }
pub enum ConflictCount {
    Counted { lines: LineCounts, paths: Vec<String> /* ≤ 5, git's order */, more_paths: u32, not_text: u32 },
    NotCounted { why: NotCountedReason },
}
pub enum NotCountedReason { Checking, GitTooOld, NoRemote, RemoteUnreachable, CommitsUnknown, HeadMoved,
                            FetchFailed, GitFailed, TooSlow }

// yamt-merge-requests — not IPC
pub(crate) enum Merged { Clean, Conflicts { count: ConflictCount } }      // MergedPairs: Pair → Merged
```

`count` lives inside `Conflicts` (vision 4: no counts on a row without a conflict; one state per row, plan #138).
GitLab's fold alone gives `notCounted { checking }`; the check replaces it. Because GitLab's answer now differs from
any local result, the existing rule "send when the readiness differs from GitLab's" sends every locally conflicting
row (a counted one is never equal to `checking`) and stays the one sending rule. New: when the check ends, every row
whose GitLab answer is a conflict and that no local merge decided is sent with its reason (rule 3).

| reason              | when (the first that applies to the row)                                                         | words after "yamt could not count its lines: "           |
| ------------------- | ------------------------------------------------------------------------------------------------ | -------------------------------------------------------- |
| `checking`          | GitLab's answer, before the check reports (never sent by the check)                              | (own line) "yamt is still merging it to count its lines" |
| `commitsUnknown`    | no `diffHeadSha`; target or head ref not advertised; a target holding `:`                        | "GitLab or the remote does not name its latest commit"   |
| `headMoved`         | head ref ≠ `diffHeadSha` (a push in flight)                                                      | "its branch changed since GitLab last looked"            |
| `gitTooOld`         | git < 2.38                                                                                       | "git 2.38 or newer is needed"                            |
| `noRemote`          | no remote names the project                                                                      | "no remote of this checkout is the GitLab project"       |
| `remoteUnreachable` | `ls-remote` failed                                                                               | "the remote could not be reached"                        |
| `fetchFailed`       | the row's commits needed the fetch that failed                                                   | "its commits could not be fetched"                       |
| `gitFailed`         | `missing_commits`, `merge-tree` or a blob read failed (a blob a partial clone lacks included)    | "git could not merge or read it"                         |
| `tooSlow`           | the merge timed out, did not start before the 60 s phase limit, or the count passed its deadline | "merging and counting took too long"                     |

Per-row reasons found before a stop win (a row without `diffHeadSha` is `commitsUnknown` even when `ls-remote`
fails); the stop's reason applies to every row it left unexamined.

### 2.3 Words (rule 1, the window's words, plan #138)

```
Has conflicts. Also blocked: discussions are unresolved      ← line 1 exactly as today
To resolve: 12 lines added, 3 removed, 8 conflict lines      ← counted ("1 line added", "1 conflict line")
7 conflicting files:                                          ← paths.length + morePaths ("1 conflicting file:")
src/a.ts                                                      ← each of `paths`, one per line
…
and 2 more                                                    ← morePaths > 0
1 file not counted: not text                                  ← notText > 0 ("2 files not counted: not text")
```

A counted conflict naming no file (exit 1 with an empty file list: a directory-rename conflict, git-merge-tree(1)
"MISTAKES TO AVOID") shows line 1 and "git names no conflicting file" in place of lines 2–5. Not counted: line 1,
then "yamt could not count its lines: <reason>" (or the `checking` line). "To resolve" rather than "Resolve shows":
the same words fit a fork's row, which the Resolve button refuses (plan #139) but whose conflict is the same.

### 2.4 The cost bound and the detector

Counting runs on the check's worker right after a conflicting `merge-tree`, so it inherits "two at a time"; its
deadline is the merge's own `MERGE_TIMEOUT` (10 s) from the merge's start, checked between files, so one pair costs at
most 10 s plus one file's diff (≤ ≈ 2 s for two 8 MiB sides, from the 1.0 s measured per diff `[INFERENCE]`).
Sizes first (`local_blob_sizes`, one `cat-file --batch-check`): a side over 8 MiB is never read. Then one
`local_blob_reader` per pair, one file's three blobs in memory at a time (≤ 24 MiB per worker). Nothing fetched,
nothing written (RK52 holds: `cat-file` reads only). A pair is counted once per run: the count is remembered with
the outcome (rule 2), a too-slow count too.

Detector of "the hover counts what Resolve's window shows" (proposed **RK80**): `merge-requests`
`tests/local_conflicts.rs` `the_counts_are_those_of_the_window_resolve_opens` runs `yamt_local_merge::start` (Resolve
itself) in a copy of the scenario checkout, opens `yamt_session::MergeSession` there, sums `line_counts` over each
loaded file's chunks (unsupported files as not text) and compares with the check's `Counted` for the same rows. It
needs `yamt-session` and `yamt-local-merge` as **dev-dependencies** of `yamt-merge-requests` (precedent: `yamt-review`
is one, `crates/merge-requests/Cargo.toml:18-21`; `just arch-check` reads normal edges only,
`scripts/arch-check.sh:4-5`).

## 3. Options

### Option A — the check counts each conflicting pair as it merges it; counts ride on `Readiness::Conflicts` (recommended)

- **Structures.** §2.2 as written.
- **Flow.** `merge_and_send`'s per-pair closure: `merge_tree` → `Conflicts { stages }` → `conflict_count(repo,
  &stages, started + MERGE_TIMEOUT)` → `Merged::Conflicts { count }` → `memory` → `readiness_after(&merged)` → sent
  (always: a count differs from `checking`). At the end the undecided GitLab conflicts are sent with their reasons.
- **Files.** merge-core `src/text.rs`, `src/count.rs` (new), `src/lib.rs`, `tests/counts.rs` (new), `AGENTS.md`;
  session `src/decode.rs`, `AGENTS.md`. gitio `src/merge_tree.rs`, `src/entry.rs`, `src/blob.rs`, `src/repo.rs`,
  `tests/local_check.rs`, `AGENTS.md`. merge-requests `Cargo.toml`, `src/row.rs`, `src/readiness.rs`, `src/check.rs`,
  `src/check/tests.rs`, `src/conflict_count.rs` (new), `src/lib.rs`, `src/page/tests.rs`, `tests/local_conflicts.rs`,
  `AGENTS.md`; `src-tauri/src/merge_requests/tests.rs`, `list.rs` (its comment); `scripts/local-conflicts-repo.sh`,
  `tests/glab/local-conflicts/graphql-page-1.json`, `tests/glab/README.md`. Frontend: `mergeRequests/internal/
  readiness.ts`, `size.ts` (export `counted`), `index.ts`, tests, `ipc/fixtureMergeRequestData.ts`,
  `fixtureMergeRequests.ts` and the tests holding a `conflicts` literal; `AGENTS.md` of `mergeRequests/`, `ipc/`.
- **Risks.** (1) A repository whose conflicts are many and large spends up to 10 s per pair counting, so fewer
  pairs fit in the 60 s phase; the rest are `tooSlow` this load and merged by the next `[INFERENCE]`. (2) The
  `.gitattributes` difference (§1). (3) `MergeOutcome` loses `Copy`: every user changes in the same slice.
- **Tests.** merge-core: one case per chunk kind, the four properties (symmetry, no change → zero, `local == remote`
  → no conflict lines, no conflict → `added − deleted` = the line delta of `apply_non_conflicting`), the moved text
  tests. gitio: the stages `merge_tree` lists equal `ls-files -u` after a `git merge` of the same commits with 2/3
  swapped; `-z` paths with spaces; local blob reads of a partial clone fetch nothing. merge-requests: the counting
  over a tempdir merge (five paths and more, not text, a deleted side, the deadline), the reasons' sweep, the
  scenario (counts, reasons, remembered counts) and RK80's end-to-end test. Web: words per case, fixture.
- **Visions.** 2 (one counting rule in merge-core over the window's own chunk call; one text rule; one state per
  row; one sending rule), 4 (counts only inside `Conflicts`; reasons a closed enum), 5 (no command, no source
  method, no dependency outside the workspace), 1 (one function per step: merge, count, fold).
- **Cost.** ≈ 350 (core) + 1,250 (check) + 350 (web) changed lines; one IPC field, two IPC types; `MergedPairs`
  holds counts; the hover's words grow from one line to up to nine.

### Option B — count on the first hover through a new command

- **Structures.** As A in merge-core and gitio; `Readiness::Conflicts` unchanged; `MergeRequestState` gains
  `conflicting: Mutex<HashMap<MergeRequestIid, Pair>>` written by the check; a command `count_conflicts(iid) ->
  CountReply { counted { … } | notCounted { why } }`; `MergeRequestSource.countConflicts(iid)` in three
  implementations; the window keeps per-row count state with a generation (as `ui/mergeRequestLinks.ts`, RK70).
- **Flow.** The icon's first hover asks; the tooltip reads "Counting…" until the answer, then the words.
- **Gain.** Blobs read only for rows the user hovers.
- **Costs.** A second state per row beside `readiness` and a second writer of a row's conflict facts (vision 2);
  the tooltip's text changes while shown; rule 3's reasons still need the check's per-row sweep; a new command in
  PM6's lists and `ipc-contract`; a refresh race to design (the pair of an older load). Rule 2's "remembered keeps its
  counts" needs a second cache keyed by pair.
- **Visions.** Saves work (5) at the price of 2 and 1. **Cost.** ≈ A + 500 lines, one command, one new risk row.

### Option C — the merge window's own code counts: `yamt-session` over the check's stages

- **Structures.** `yamt_session::count_stages(root, stages: Vec<StageEntry>) -> ConflictCount` reusing `stored`,
  `content` and `compute_chunks` exactly; `check_conflicts` takes a `count: &(dyn Fn(&[StageEntry]) -> ConflictCount
  - Sync)` the shell builds.
- **Gain.** No restatement of the file-kind rule (links, submodules, deleted sides) in `merge-requests` (≈ 20 lines
  in A).
- **Costs.** `src-tauri` may not name gitio types (PM1): `merge-requests` must re-export `StageEntry` or wrap it; a
  closure threaded from the shell into the check's worker threads; session gains an entry point that is not a
  session; the count's deadline sits in another crate than the merge's. A's end-to-end test already proves A's rule
  equal to session's.
- **Visions.** 2 marginally better, 1 and 5 worse. **Cost.** ≈ A + 200 lines and a new crate edge's worth of
  indirection.

## 4. Recommendation

**Option A.** The count is a by-product of the merge the check already runs, stored where that merge's outcome is
already stored, and carried by the one readiness the row already has; the existing "sent when it differs" rule does
the sending. One counting rule sits in merge-core beside `compute_chunks`, one text rule moves there from session, and
an end-to-end test runs Resolve and the merge window themselves to prove the numbers equal (RK80). Cost: three
implementation slices (≈ 1,950 changed lines), the IPC's `Readiness::Conflicts` gains `count`, two new IPC types and
merge-core's `LineCounts`; `MergeOutcome` gains its stages; `yamt-merge-requests` gains `yamt-merge-core` as a
dependency (allowed by PM1) and two dev-dependencies.

### Decisions taken (each a default the owner may veto, OR13)

1. Additions/deletions are the non-conflict chunks' lines; conflict lines are the conflict chunks' local + remote
   lines; each chunk counted once (`BothSame` too) — §2.1, the window's own split (vision 2).
2. Only git's conflicted files count; clean files are not shown by the merge window (vision 2).
3. Files the window cannot show as text are listed and counted as "not text", adding no lines (vision 4: no guessed
   numbers).
4. The text rule moves to merge-core; session maps it (vision 2).
5. Five paths are chosen in Rust (`SHOWN_PATHS`), in git's order (sorted by path); the window adds "and N more"
   (vision 2: one constant, beside its user; small IPC).
6. The count shares the merge's 10 s deadline, checked between files; a pair counted too slowly is remembered as
   `tooSlow` (vision 5: no second tunable; rule 2).
7. The check keeps its merge order; counts are order-free (property test) and proven equal to Resolve's (RK80).
8. A partial clone's missing blob is never fetched by the count: `gitFailed` (RK52's spirit: no hidden network).
9. Fork rows are counted like the others; the words say "To resolve" (vision 5: one rule for every row).
10. Nine reasons, worded in the window (plan #138 "words in the window").
11. `yamt-session` and `yamt-local-merge` become dev-dependencies of `yamt-merge-requests` for RK80's test.

### Proposed plan §2 row (DR5: the orchestrator records it)

| #   | **Decision**                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             | Rejected alternatives & why                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              | Vision  |
| --- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------- |
| 208 | **The conflict icon's hover counts the lines the merge window Resolve opens would show** (owner 2026-12-07, request `docs/slices/request-mr-list-fixes.md` part C; design `briefs/mr-conflict-counts-design.md` option A). The local check's conflicting `merge-tree --write-tree -z --no-messages` lists its conflicted stages (`MergeOutcome::Conflicts { stages }`); the check counts them on its worker before the next merge: per conflicted path, the stages read without a fetch (sizes first, over 8 MiB never read), decoded by merge-core's text rule (moved from session), `compute_chunks(base, source, target, &Options::default())`, `line_counts` — non-conflict chunks' lines added (`side.len`) and deleted (`base.len`), conflict chunks' `local.len + remote.len` —, within the merge's 10 s from its start. `Readiness::Conflicts { also, count: ConflictCount = counted { lines, paths (≤ 5), morePaths, notText } \| notCounted { why } }`; GitLab's fold gives `checking`; `MergedPairs` keeps the count with the outcome; the check sends every GitLab conflict it could not merge with one of nine reasons. Words: line 1 as before, "To resolve: N lines added, N removed, N conflict lines", the paths, "and N more", "N files not counted: not text", or "yamt could not count its lines: …" | count on hover through a new command (a second state per row and a second writer, a command and a refresh race, for blob reads saved on unhovered rows); counting in `yamt-session` through a shell closure (PM1 forbids the shell naming gitio types; more layers, while an end-to-end test proves A equal to session's rule); the merge request's own +/− or the merge into the target (the owner chose the Resolve window's view); lines per pane (a `BothSame` change counted twice, unlike the window's one change) | 2, 4, 5 |

### Shared edits for the orchestrator (no slice owns them)

- `Cargo.lock`: `yamt-merge-requests`'s dependency lists gain `yamt-merge-core` (normal) and `yamt-session`,
  `yamt-local-merge` (dev) when `mr-conflict-counts-check` builds; commit it with that slice.
- `just bindings` after `mr-conflict-counts-check` lands, before `mr-conflict-counts-web` starts (`Readiness`,
  `ConflictCount`, `NotCountedReason`, `LineCounts`).
- Docs keeper (`skill://orchestrate` §6): `docs/architecture.md` §3.1 (`text.rs`, `count.rs`: `WhyNotText`,
  `is_binary`, `decode_texts`, `LineCounts`, `line_counts`), §3.2 (`MergeOutcome::Conflicts { stages }`,
  `is_regular_file`, `local_blob_sizes`, `local_blob_reader`), §3.3 (decode now maps merge-core's rule), §3.9 (the
  count, `Merged`, the reasons' sweep, `conflict_count.rs`), §4 (`Readiness.conflicts.count`, the two types, the
  `list_merge_requests` line in `skill://ipc-contract`: "then each row the check changed, and each GitLab conflict it
  could not merge, with why"); `skill://project-map/tree.md` (`crates/merge-core/src/text.rs`, `count.rs` — `just
  map-check` fails without them, PM6) and `state.md` (`MergedPairs` holds counts); `crates/session/AGENTS.md`'s "owns
  decode" sentence if the slice did not; risk register: RK6's owner and detector (`yamt-merge-core` `text.rs`
  `decode_texts` + its tests; session maps), RK52's detector (`local_blob_sizes`, `local_blob_reader` join the
  check's calls), new **RK80** — "the conflict hover counts other lines than the merge window Resolve opens shows
  (another merge, swapped or other stages, another chunk rule or option), names another merge's files, or the count
  fetches, writes or outlives the merge's deadline" — owner `yamt-merge-core` `line_counts` + `yamt-merge-requests`
  `conflict_count.rs`; detector `the_counts_are_those_of_the_window_resolve_opens`, `line_counts` properties,
  `merge_tree_lists_the_stages_git_merge_leaves`; `docs/plan.md` row 208.

## 5. Slice graph

| order | brief                                                                                                                      | owner     | needs                                                       | runs beside                           |
| ----- | -------------------------------------------------------------------------------------------------------------------------- | --------- | ----------------------------------------------------------- | ------------------------------------- |
| 1     | `mr-conflict-counts-core.md` — merge-core's text rule and `line_counts`; session maps                                      | rust-impl | —                                                           | nothing (slice 2 compiles against it) |
| 2     | `mr-conflict-counts-check.md` — `merge_tree`'s stages, local blob reads, the count, the reasons, the scenario, RK80's test | rust-impl | 1 landed                                                    | nothing                               |
| —     | orchestrator: commit `Cargo.lock`; `just bindings`                                                                         | —         | 2 landed                                                    | —                                     |
| 3     | `mr-conflict-counts-web.md` — words, fixture, WebKit, real app (**wires the window**)                                      | web-impl  | 2 + bindings, and `mr-list-fixes-web` (parts A/B) committed | the docs keeper                       |
| 4     | `mr-conflict-counts-verify.md` — `just check`, WebKit, real app                                                            | verifier  | 3 and the docs keeper                                       | —                                     |

Sequential by construction: slice 2 calls slice 1's functions, slice 3 needs the generated bindings (PM4), and
slice 3's test files are parts A/B's until their commit lands.
