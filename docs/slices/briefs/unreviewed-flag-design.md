# Unreviewed flag — design: `yamt --diff=!<iid> --unreviewed` and `yamt --diff=!<iid>`

Agent `UnreviewedFlagDesign` (designer). Request: `docs/slices/request-unreviewed-flag.md` (rules 1–5; owner's answer 1:
`yamt --diff=!<iid>` alone opens the merge request's changes window). Base commit `c7616518`. Plan rows read: §2 #195,
#196, #199, #201, #204 (and #107, #117, #132 through the briefs they cite). Facts carry their source (`path:line` at the
base commit, a doc, a manual) or are marked `[INFERENCE]`.

## 0. Facts in the tree

**The window's list and its rule (the thing the terminal must reproduce).**

- The ⋮ item copies `unreviewedPaths(files, marks, mode)` = `sidebarOrder(files, mode)` filtered by `!isReviewed`
  (`frontend/src/ui/rangeFolderSums.ts:72-79`). In list mode `sidebarOrder` returns the very same array it is given
  (`frontend/src/ui/fileTree.test.ts:220-224`), which is `RangeStart.files`.
- `isReviewed(marks, file)` is `marks.get(file) === "reviewed"` (`frontend/src/ui/rangeReviewed.ts:53-55`); its other
  readers are the count, the toggle's next file, `leftToReview`, `reviewedFolders` and `RangeView.vue`'s button
  (`rangeReviewed.ts:102,125,134`, `rangeFolderSums.ts:40,60`, `RangeView.vue:80`).
- `RangeStart.files` is `Range.entries` cloned (`crates/range/src/open.rs:90-98`); `entries` are built once by
  `Resolved::list` after `sort_by_display_path` (`open.rs:76-85`); `entries[i]` has id `i` (`open.rs:31-32`). An entry's
  `path` is the new path, the old one for a deleted file (`crates/range/src/lib.rs:61`), the same field the window's
  `unreviewedPaths` reads.
- Rust classifies each listed file once: `Reviewed` while the stored right side `(id, kind)` equals today's, else
  `ChangedSinceReview`; a listed file without a mark is `None` (`crates/reviewed/src/store.rs:188-209`).
  `ReviewMark { Reviewed, ChangedSinceReview }` is generated into the window's types (`crates/reviewed/src/lib.rs:18-23`).
  `ReviewedStore::marks` answers only the marked files (`store.rs:52-64`). **Rust has no "not reviewed" predicate
  today**: the #201/#204 rule ("only `reviewed` counts") lives only in TS.

**Reading marks without writing.**

- `ReviewedStore::open` writes: under the folder's lock it drops marks on unlisted paths and rewrites `reviewed.json`,
  and sweeps `texts/` (`store.rs:29-50,163-186`); `lock` creates the folder and a `lock` file (`stored.rs:170-183`).
  So the window's open path breaks rule 3 ("read, never written").
- `read_reviewed(folder, review)` takes no lock and answers no marks for a missing file (`stored.rs:185-198`); every
  write is a temp file + rename (`stored.rs:282` `write_atomically`; `crates/reviewed/AGENTS.md`), so a lock-free read
  sees one whole file. Pruning only removes marks on paths the range does not list, which `classified` never looks up
  (`store.rs:189-199`): a lock-free read classifies every listed file exactly as `open` does.

**Finding the merge request's changes.**

- `prepare_open(repository, glab, iid, range_dir)`: glab missing → `GlabMissing`; `logged_in_project` (glab auth status
  - `glab api projects/:fullpath`, `project.rs:90-109`); the GraphQL details (`open.rs:95-127`: `mergeRequest` null or
    state ≠ `opened` → `NotOpen`, no `diffRefs` → `Preparing`); `fetch_unless_local` (no ref written, `open.rs:168-190`);
    `Resolved::resolve` of `<base_sha>..<head_sha>`; then `require_not_shown`, the pair lock **tried**, held →
    `AlreadyOpen` (`open.rs:69-91,210-217`). Rule 3 forbids that last step for `--unreviewed`.
- `gitlab_repository(folder)` finds the repository and its GitLab remotes offline, `None` without either
  (`crates/merge-requests/src/detect.rs:28-52`).
- `RangeToOpen { root, spec, project, iid, names }` (`crates/merge-requests/src/lib.rs:202-215`); the page starts a
  second yamt with `--diff=<spec> --repo <root> --review-of=<project>!<iid> --mr-title/--mr-source/--mr-target`
  (`src-tauri/src/second_window.rs:45-60`), pinned by the RK42 round trip (`second_window.rs:134-160`). The page's
  open is `opened()` = `prepare_open` then `start_range` (`src-tauri/src/merge_requests.rs:115-125`).
- `OpenReply` (`lib.rs:141-185`) has window words only, in TS: `openReplyText` (`frontend/src/ui/mergeRequestsText.ts:246-277`),
  glab's in `frontend/src/ui/glab.ts:1-11`. Rust has none for the terminal.

**The CLI and the data folder.**

- `args::parse` → `Invocation { Merge | Compare | Range | Help | Version }`; `--diff=<text>` always goes to
  `RangeSpec::parse` (`src-tauri/src/args.rs:51-69,211-226,286-288`); `RangeSpec::parse` of a text without dots fails
  `NoDots` (`crates/range/src/spec.rs:38-42`). `--ai` and `YAMT_AI` are merged into one `ai` at parse
  (`args.rs:267,278`).
- `lib.rs` `run`: `init_tracing()` first, INFO by default, to **stderr** (`src-tauri/src/lib.rs:47-55,101-110`); a parse
  error prints the problem and `USAGE` (`lib.rs:75`). `Ending::report` prints `yamt: <message>` on stderr;
  `Exit::Failure` = 2 (`src-tauri/src/outcome.rs:9-35`).
- `run_range` resolves, then `open_with_data_folder` builds the tauri app, asks `app.path().data_dir()` and calls
  `manage_range_in`, which takes the pair lock, lists, opens `ThreadStore` and `ReviewedStore`
  (`src-tauri/src/range.rs:35-91`, `src-tauri/src/window.rs:104-127`). `<data_dir>/yamt/reviewed` (`range.rs:20`,
  `window.rs:129-132`); `review_of` → `ReviewOf::MergeRequest { project, iid }` (`range.rs:110-115`).
- tauri 2.12.1's `data_dir()` is `dirs::data_dir()` (`~/.cargo/registry/.../tauri-2.12.1/src/path/desktop.rs:75-76`);
  `dirs` 7.0.0 is already in the build through tauri (`Cargo.lock:619-626`). Building a tauri app initialises the
  windowing toolkit `[INFERENCE: GTK needs a display; a terminal command should not]`.

**Tests and the fake GitLab.**

- Scenario `tests/glab/merge-requests/` on `scripts/range-repo.sh`'s repository: !12 = `531ea52..feature`
  (`9c1ba3f`, local), !13's head only in the fake GitLab (fetched), !14 preparing, !15 merged
  (`tests/glab/README.md:132-147`); `feature` has two commits (`scripts/range-repo.sh:67-89`), so `feature~1` is a
  "before the push" head for !12. A GraphQL answer whose file is missing makes the fake exit 2 (README:60), not GitLab's
  `mergeRequest: null`.
- `Glab::at(link)` on a symlink beside a `glab.env` (`crates/merge-requests/tests/fake_glab/mod.rs:13-36`); the app
  tests' child-process PATH variant (`src-tauri/src/merge_requests/tests.rs:238-264`); the binary's own tests run
  `CARGO_BIN_EXE_yamt` (`src-tauri/tests/cli.rs:8-14`).
- `app-session start-app --range <text>` passes `--diff=<text>` unchecked (`frontend/scripts/app-session/startArgs.ts:75-79,252-253`);
  `--home` sets `HOME` and unsets `XDG_DATA_HOME` (`start.ts:106-118`), so the data folder is `<home>/.local/share/yamt`.

**The shell.** In an interactive bash, history expansion is on by default and `!<n>` is replaced by history line `n`
unless the `!` is quoted (GNU Bash manual §9.3, <https://www.gnu.org/software/bash/manual/html_node/History-Interaction.html>).
`yamt --diff=!12` typed bare runs with history line 12 in place of `!12` `[INFERENCE: zsh does the same by default]`.

## 1. Decided the same way by every option

1. **List and order (rule 2).** The paths are `Range::entries()`'s `path`s, in that order — the very array the window
   sends as `RangeStart.files` and its list view shows. Not reviewed = no mark or `ChangedSinceReview`.
2. **Range (rule 2).** GitLab's current `base_sha..head_sha`, commits fetched as the window's open fetches them; the
   marks' review is `ReviewOf::MergeRequest { project: <logged-in project's full path>, iid }`, the key the window gets
   through `--review-of` (same `project` source: `prepare_open`'s `full_path`, `open.rs:78,87`).
3. **Output (rules 2, 4).** The list is computed whole before anything is written; each path then `path\n` on stdout;
   none left → nothing. Any refusal: `yamt: <one line>` on stderr, exit 2, stdout empty. A reader gone (`| head`,
   `BrokenPipe`) ends quietly with exit 0; any other write error is one line, exit 2. Logs off by default for
   `--unreviewed` (`YAMT_LOG` still turns them on), so stderr holds only the reason.
4. **Flags (rule 5).** `--diff=!<iid>`: a `--diff=` text that starts with `!` and holds no `..` is a merge request
   number (`!` + a u32 > 0, else refused naming the form); `--diff=!a..b` stays a range. `--unreviewed` needs it;
   `--unreviewed` with `--mr` or `--ai` refused naming the flag (`YAMT_AI` in the environment is ignored: no window);
   `--review-of`/`--mr-*` with `--diff=!<iid>` (either mode) refused: the lookup supplies them. `--help` documents both,
   quoted (`'--diff=!<iid>'`).
5. **Window (owner's answer 1).** `yamt --diff=!<iid>` runs `prepare_open` exactly as the page's `opened()` does (so an
   already-shown range answers `AlreadyOpen`), then opens the range window **in this process** with
   `RangeOf::MergeRequest { project, iid, names: Some(names) }` — what the page's second yamt parses from its arguments
   (pinned against `range_arguments`); `--ai` and `--mr` as for any range window. In-process keeps `--mr` (the page's
   second yamt is never given a start screen, `second_window.rs:45-60`) and matches `yamt --diff=a..b`: the terminal
   waits for the window (open question 3).
6. **Terminal words.** One exhaustive `match` over `OpenReply` in `src-tauri` gives the terminal's line; the window's
   words stay in TS. They are two surfaces (the window says "no longer open" of a row it listed; the terminal is given a
   number that may never have existed: "!99 is not an open merge request of this project"), so they are written for
   each, glab's words copied (`glab is not installed (not found on PATH)`, `glab is not logged in: <detail>`,
   `glab failed: <message>`).

## 2. Options

### Option A — read-only Rust path: `yamt-reviewed::unreviewed_paths`, a lock-free lookup in `yamt-merge-requests`, src-tauri composes (recommended)

**Data structures first.**

```rust
// crates/reviewed/src/store.rs (pub use from lib.rs)
/// The listed paths whose mark is not Reviewed, in `Range::entries` order; reads without the lock, writes nothing.
pub fn unreviewed_paths(reviewed_dir: &Path, review: &ReviewOf, range: &Range) -> Result<Vec<String>>;

// crates/merge-requests/src/lib.rs + open.rs
pub struct MergeRequestChanges { pub to_open: RangeToOpen, pub resolved: Resolved }
pub fn merge_request_changes(repository: &GitLabRepository, glab: Option<&Glab>, iid: MergeRequestIid)
    -> Result<MergeRequestChanges, OpenReply>;          // lookup + fetch + resolve; takes no range_dir: no lock by type
pub fn prepare_open(..) // unchanged signature: merge_request_changes, then require_not_shown

// src-tauri/src/args.rs
Invocation::MergeRequest { iid: MergeRequestIid, repo: PathBuf, ai: Ai, start: StartScreen }
Invocation::Unreviewed { iid: MergeRequestIid, repo: PathBuf }
```

**The rule in two languages, enforced.** The fact "which `ReviewMark` counts as reviewed" now has one site per
language: `unreviewed_paths`' `match` over `Option<ReviewMark>` with no wildcard arm (clippy
`wildcard_enum_match_arm = deny`, architecture §7), and `isReviewed` rewritten as a `switch` over
`ReviewMark | undefined` with a `never` default (oxlint `switch-exhaustiveness-check`). Both match the **generated**
enum: a variant added in Rust fails `cargo build` until Rust decides it and, after `just bindings`, fails
`pnpm typecheck` until `isReviewed` decides it. Today's `=== "reviewed"` would silently call a new variant
unreviewed. Classification itself stays one function, `classified`, shared by `open` and `unreviewed_paths`.

**Flow of `--unreviewed`:** `gitlab_repository` → `Glab::find` → `merge_request_changes` → `resolved.list()` →
`unreviewed_paths(<dirs::data_dir>/yamt/reviewed, MergeRequest { project, iid }, &range)` → print. No pair lock, no
`ReviewedStore::open`, no tauri app.

**Data folder.** `window.rs` gains `yamt_folder()` = `dirs::data_dir()` joined `yamt`, used by `open_with_data_folder`
too (one source for both); a test pins `tauri::test::mock_app().path().data_dir() == dirs::data_dir()`, so a tauri
upgrade that moved it fails a test instead of losing users' data. `dirs` becomes a direct dependency of `yamt-app`
(DR3: tauri exposes its path resolver only through a built app, which needs a display; `dirs` 7.0.0 is already
compiled in).

**Files.** `crates/reviewed/src/{store,lib}.rs`, `crates/reviewed/tests/reviewed.rs`, `crates/reviewed/AGENTS.md`;
`frontend/src/ui/rangeReviewed{,.test}.ts`; `crates/merge-requests/src/{open,lib}.rs`, `tests/open.rs`, `AGENTS.md`;
`src-tauri/src/{args.rs, args/tests.rs, lib.rs, window.rs, range.rs, range/tests.rs, second_window.rs,
merge_request_lookup.rs (new), unreviewed.rs (new), unreviewed/tests.rs (new)}`, `src-tauri/tests/cli.rs`,
`src-tauri/Cargo.toml`, `src-tauri/AGENTS.md`; `tests/glab/merge-requests/graphql-merge-request-99.json` (new),
`tests/glab/README.md`; root `Cargo.toml` + `Cargo.lock` (orchestrator: `dirs = "7"`).

**Risks.** (a) The terminal's words and the window's drift (§1.6; accepted: two surfaces). (b) A path holding a newline
prints over two lines — the ⋮ copy has the same property (accepted edge, non-goal JSON). (c) `!<iid>` typed unquoted in
bash/zsh is rewritten by the shell before yamt sees it (open question 1). (d) RK79 grows a case: a read path that
writes or locks; pinned by tests below. (e) RK42: `--diff=!<iid>`'s window must equal the page's second yamt; pinned
by a round-trip test against `range_arguments`.

**Tests.** Per slice in the briefs: `unreviewed_paths` (list order, changed since review, no folder → every path and
nothing created, marks on unlisted paths and `texts/` left byte-for-byte, a held `lock` does not block it, newer/broken
refused); `merge_request_changes` found while another window holds the pair lock, `prepare_open` still `AlreadyOpen`;
args parse/refusals; `--unreviewed` over the fake glab (list order, a file changed since its mark, all reviewed → empty,
a window holding the pair lock, !99, no GitLab remote, broken marks, glab missing, `BrokenPipe`); the binary end to end;
the window's `RangeOf` against `range_arguments`; the data folder pin.

**Visions.** 2 (one classifier; one data-folder function; the list order is the window's own array), 3 (exhaustive
matches on a generated enum, the data-folder pin, the RK42 pin), 4 (`MergeRequestChanges` has no lock by type;
`MergeRequestIid` in the new invocations), 5 (no new crate; `dirs` already compiled in), 1 (one straight function per
step).

**Cost.** 3 build slices (~1,500 changed lines with tests, `[INFERENCE]`) + verify; one direct dependency; two plan rows.

### Option B — reuse the window's startup path headless

**Data structures.** None new in the crates: `Invocation::Unreviewed` runs `open_with_data_folder` without showing a
window, `manage_range_in` builds `RangeState` (pair lock, `ThreadStore`, `ReviewedStore::open`), then filters
`ReviewedStore::marks()` with a Rust predicate and prints.

**Files.** `src-tauri/src/{args,lib,range,window}.rs` only.

**Risks.** Breaks rule 3 twice: the pair lock refuses when a window shows the range (`range.rs:68-69`), and
`ReviewedStore::open` rewrites `reviewed.json` and sweeps `texts/` (`store.rs:163-186`). Needs a display (tauri app
built). Starts the AI's and merge-request state for nothing.

**Visions.** 5 (fewest files) against the request's rules and 1 (a window path that prints instead of showing).

**Cost.** ~400 lines; fails rule 3 and rule 4 (logs and toolkit messages on stderr) `[INFERENCE for the latter]`.

### Option C — the rule only in Rust, sent to the window

**Data structures.** `list_reviewed` answers every file `{ file, mark: ReviewMark | null, reviewed: bool }`; `isReviewed`
reads `reviewed`; the terminal uses the same Rust predicate.

**Files.** A's crates, plus an IPC change, `just bindings`, `ipc/` domain/tauri/fixture sources, `rangeReviewed.ts` and
its tests.

**Risks.** The window still needs `mark` (the since view, the list icon, `ChangedSinceReview`), so the bool is a second
field for one fact, derivable from the first (vision 2 the other way round); an IPC contract change for a one-line rule.

**Visions.** 2 (one predicate) against 2 (two fields for one fact) and 5.

**Cost.** A + ~400 lines across the IPC boundary and the window.

## 3. Recommendation — option A

A is the only option that honours rule 3 (no lock, no write) and rule 4 (only the reason on stderr) while listing
exactly the window's array with the window's classifier. The predicate becomes two exhaustive matches over one generated
enum, so the TS copy cannot drift silently; C's single-language predicate costs an IPC change and a redundant field.
Cost: three build slices, `dirs` as a direct dependency (already compiled in), two plan rows.

**Why the window open is not a slice of its own.** Both `--diff=!<iid>` modes are parsed in `args.rs` and dispatched in
`lib.rs`; whichever src-tauri slice comes second would edit the first's files (Owned globs must be disjoint), and a
first slice that only adds the callee leaves it unused (`clippy -D warnings` fails on dead code). The window open needs
nothing new from the crates (it is `prepare_open` + `run_range`), so it is a separate step with its own acceptance block
in `unreviewed-flag-cli` (Change step 5, Acceptance "Window").

**Proposed plan rows (DR5, for the orchestrator):**

- **#205 `yamt --diff=!<iid>` opens a merge request's changes window; with `--unreviewed` it prints its files not yet
  reviewed** (owner 2026-12-02, request `docs/slices/request-unreviewed-flag.md` rules 1–5 and answer 1; design
  `briefs/unreviewed-flag-design.md` option A; extends #195, #199, #204). `--diff=` text starting `!` without `..` is a
  merge request number of the repository's GitLab project. Alone: `prepare_open` as the page, then the range window in
  this process with `--review-of`'s marks and the names (equal to the page's second yamt, RK42 test); `--ai`, `--mr`
  kept. With `--unreviewed`: `merge_request_changes` (lookup + fetch, no pair lock) then
  `yamt_reviewed::unreviewed_paths` (lock-free read of `reviewed.json`, nothing written, `classified` shared with
  `open`): `Range::entries` order (= `RangeStart.files`, the list view), not `Reviewed` = no mark or changed since
  review; `path\n` each on stdout, nothing when none; a refusal `yamt: <line>` on stderr, exit 2, stdout empty; logs off
  unless `YAMT_LOG`; refused with `--mr`/`--ai`/`--review-of`/`--mr-*`. The reviewed rule is one exhaustive match per
  language over the generated `ReviewMark` (`unreviewed_paths`, `isReviewed`). Rejected: the window's startup path
  headless (takes the pair lock, rewrites `reviewed.json`, needs a display), the rule only in Rust sent over IPC (a
  second field for one fact), a detached second yamt for the window (loses `--mr`). Visions 2, 3, 4.
- **#206 `yamt-app` takes `dirs` (7, already in the build through tauri) for `<data_dir>/yamt` without a window**
  (DR3): tauri's path resolver needs a built app, which needs a display; `window.rs` `yamt_folder()` serves the
  window and the terminal; a test pins it to tauri's `data_dir()`. Visions 2, 3, 5.

**Proposed risk-register amendment.** RK79 gains "a terminal read that locks or writes the marks"; owner
`yamt-reviewed` `unreviewed_paths`, tests in `unreviewed-flag-marks`.

## 4. Slices (recommended option)

| slice                    | agent     | owns                                                                                                                            | needs                                                  |
| ------------------------ | --------- | ------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------ |
| `unreviewed-flag-marks`  | rust-impl | `crates/reviewed/**`, `frontend/src/ui/rangeReviewed.ts`, `frontend/src/ui/rangeReviewed.test.ts`                               | —                                                      |
| `unreviewed-flag-lookup` | rust-impl | `crates/merge-requests/src/open.rs`, `crates/merge-requests/src/lib.rs`, `crates/merge-requests/tests/open.rs`, its `AGENTS.md` | —                                                      |
| `unreviewed-flag-cli`    | rust-impl | `src-tauri/**` (listed files), `tests/glab/merge-requests/graphql-merge-request-99.json`, `tests/glab/README.md`                | marks, lookup committed; root `Cargo.toml` `dirs` line |
| `unreviewed-flag-verify` | verifier  | none                                                                                                                            | cli committed, docs keeper                             |

`marks` and `lookup` run in parallel; `cli` compiles against both. The docs keeper updates `docs/architecture.md`
(§ `src-tauri` args, the reviewed crate, the merge-requests open), `tree.md` (`merge_request_lookup.rs`,
`unreviewed.rs`) and `state.md` once, after `cli`.
