# Slice unreviewed-flag-cli — `yamt --diff=!<iid>` (the window) and `--unreviewed` (the paths)

Feature "Unreviewed flag" slice 3 of 3; needs `unreviewed-flag-marks` and `unreviewed-flag-lookup` committed, and the
orchestrator's root `Cargo.toml` line `dirs = "7"` under `[workspace.dependencies]` (with `Cargo.lock`). Request:
`docs/slices/request-unreviewed-flag.md` rules 1–5 and owner's answer 1 (the window). Design:
`docs/slices/briefs/unreviewed-flag-design.md` option A, §1 (all six points), "Why the window open is not a slice of its
own". Plan rows: #107, #111, #195, #199, #204; proposed #205, #206.

Facts (given):

- `args::parse` (`src-tauri/src/args.rs:261-300`): `--diff=<text>` → `Window::with_range` → `RangeSpec::parse`
  (`args.rs:211-226,286-288`); `Window { Merge, Compare, Range(RangeSpec) }`; `invocation(..)` maps window × repo ×
  range_of (`args.rs:302-326`); `Invocation::named` attaches `--mr-*` last (`args.rs:118-147`); `ai` merges `--ai` and
  `YAMT_AI` (`args.rs:236-242,267,278`); `USAGE` (`args.rs:6-33`); tests in `args/tests.rs` (one asserts
  `"       yamt --diff [--mr]\n"`, `args/tests.rs:95`).
- `lib.rs` `run`: `init_tracing()` before `args::parse`, default INFO, writer stderr (`src-tauri/src/lib.rs:47-55,101-110`);
  each invocation's `Ending::report()`; a parse error is `Ending::failure(format!("{problem}\n{USAGE}"))`
  (`lib.rs:75`); `from_start_dir` for a window's folder (`lib.rs:79-84`).
- `Ending::report` writes `yamt: <message>` to stderr and exits with `Exit` (`Failure` = 2) (`src-tauri/src/outcome.rs:9-35`).
- `run_range(repo, spec, ai, start, range_of) -> Ending` (`src-tauri/src/range.rs:35-55`); `manage_range_in` builds the
  reviewed folder as `app_folder.join(REVIEWED_FOLDER)` (`range.rs:20,72-73`); `range_folder(app_folder)`
  (`range.rs:117-119`); `without_controls(text)` writes control characters as spaces (`range.rs:145-156`).
- `open_with_data_folder` asks `app.path().data_dir()` (`src-tauri/src/window.rs:104-127`); `app_folder(data_dir)` =
  `data_dir.join("yamt")` (`window.rs:129-132`); tauri 2.12.1's `data_dir()` is `dirs::data_dir()`
  (`tauri-2.12.1/src/path/desktop.rs:75-76`).
- The page: `opened()` = `prepare_open(repository, glab, iid, &state.range_dir)` then `second_window::start_range`
  (`src-tauri/src/merge_requests.rs:115-125`); `range_arguments(range, ai)` and the RK42 round trip
  (`src-tauri/src/second_window.rs:45-60,134-160`).
- From `unreviewed-flag-lookup` (Contract, fixed): `MergeRequestChanges { to_open: RangeToOpen, resolved: Resolved }`,
  `merge_request_changes(repository, glab, iid) -> Result<MergeRequestChanges, OpenReply>` (no lock), `prepare_open`
  unchanged. `gitlab_repository(folder) -> Option<GitLabRepository>` (`crates/merge-requests/src/detect.rs:28-52`);
  `OpenReply` variants (`crates/merge-requests/src/lib.rs:141-185`).
- From `unreviewed-flag-marks` (Contract, fixed): `yamt_reviewed::unreviewed_paths(reviewed_dir, &ReviewOf, &Range) ->
  Result<Vec<String>>` (lock-free, writes nothing, `Range::entries` order).
- The window's words for `OpenReply`: `frontend/src/ui/mergeRequestsText.ts:246-277`; glab's: `frontend/src/ui/glab.ts:1-11`.
- Fake GitLab: scenario `tests/glab/merge-requests/` on `scripts/range-repo.sh <dir>/rr` (!12 = `531ea52..9c1ba3f`
  local, "Reminders before a card is due", `feature` → `main`; !13 fetched; !15 merged; `tests/glab/README.md:132-147`);
  `Glab::at(<symlink to scripts/fake-glab/glab>)` beside a `glab.env` (`crates/merge-requests/tests/fake_glab/mod.rs:13-36`),
  or a child test process with PATH (`src-tauri/src/merge_requests/tests.rs:238-264`); a missing GraphQL answer makes
  the fake exit 2 (README:60). `feature` has two commits (`scripts/range-repo.sh:67-89`): marks taken on
  `531ea52..feature~1` with !12's review stand for "before the push". The binary's tests run `CARGO_BIN_EXE_yamt`
  (`src-tauri/tests/cli.rs:8-14`); on Linux `dirs::data_dir()` is `$XDG_DATA_HOME` when set, else
  `$HOME/.local/share`.

## Target

Owned: `src-tauri/src/args.rs`, `src-tauri/src/args/tests.rs`, `src-tauri/src/lib.rs`, `src-tauri/src/window.rs`,
`src-tauri/src/range.rs`, `src-tauri/src/range/tests.rs`, `src-tauri/src/second_window.rs`,
`src-tauri/src/merge_request_lookup.rs` (new), `src-tauri/src/unreviewed.rs` (new), `src-tauri/src/unreviewed/tests.rs`
(new), `src-tauri/tests/cli.rs`, `src-tauri/Cargo.toml` (the line `dirs.workspace = true`), `src-tauri/AGENTS.md`,
`tests/glab/merge-requests/graphql-merge-request-99.json` (new), `tests/glab/README.md` (the `merge-requests/` entry).

Read-only: everything else; root `Cargo.toml`/`Cargo.lock` are the orchestrator's (if the `dirs` line is missing when
you start, put the exact diff in `deviations_from_brief` and add it locally to build, never in your patch).

Non-goals: writing marks; JSON; tree order; another project; the merge-request page and its words; `docs/architecture.md`,
`tree.md`, `state.md` (docs keeper).

## Contract (fixed; you may add, never change)

```rust
// src-tauri/src/args.rs
pub(crate) enum Invocation {
    // … existing variants unchanged …
    /// `--diff=!<iid>`: merge request `iid`'s changes window, as its merge-request page opens it.
    MergeRequest { iid: MergeRequestIid, repo: PathBuf, ai: Ai, start: StartScreen },
    /// `--diff=!<iid> --unreviewed`: its files not marked Reviewed, printed; no window.
    Unreviewed { iid: MergeRequestIid, repo: PathBuf },
}
// `--diff=<text>`: `text` starting with '!' and holding no ".." is a merge request number: the rest a u32 > 0, else
//   refused: format!("--diff=!{rest}: give a merge request number, such as --diff=!12"). `--diff=!a..b` stays a range.
// `--unreviewed` without `--diff=!<iid>` (alone, a merge, --diff, --diff=<range>): "--unreviewed goes with --diff=!<iid>"
// `--unreviewed` with the `--mr` / `--ai` flag: format!("--unreviewed opens no window and takes no {flag}");
//   YAMT_AI in the environment is ignored by `--unreviewed`.
// `--review-of` or any `--mr-title/--mr-source/--mr-target` with `--diff=!<iid>` (either mode):
//   "--diff=!<iid> finds its merge request's marks and names itself: it takes no --review-of, --mr-title, --mr-source or --mr-target"
// `--diff=!<iid>` with `--diff` or another `--diff=`: the existing DIFF_TWICE. `--repo` accepted (default START_FOLDER).
// USAGE gains, after the `--diff=<a>...<b>` line:
//        yamt '--diff=!<iid>' [--repo <path>] [--mr]
//        yamt '--diff=!<iid>' --unreviewed [--repo <path>]
//   after the range paragraph:
//   With --diff=!<iid>, opens merge request !<iid>'s changes as its merge-request page does: <iid> is its number in the
//   GitLab project of the repository's remote. Quote it: an interactive shell reads !<number> as a history line.
//   and among the flags:
//     --diff=!<iid>     a merge request's changes window
//     --unreviewed      with --diff=!<iid>: print the paths of its files not marked Reviewed, one per line, in the
//                       list's order, and open no window
//
// Owner's answer 2 (request): `--mr=<iid>` is the quote-free spelling of `--diff=!<iid>`, the same in every rule above.
// - `--mr=<text>` (with '=') sets the window exactly as `--diff=!<text>` does; the bare `--mr` (StartScreen) is
//   untouched, and `--mr=<iid> --mr` is `--diff=!<iid> --mr`.
// - malformed: format!("--mr={rest}: give a merge request number, such as --mr=12") (same number rule as `!`;
//   `--mr=` empty is malformed too).
// - `--mr=<iid>` with `--diff`, any `--diff=` or a second `--mr=`: the existing DIFF_TWICE refusal, its text extended
//   to "give --diff, one --diff=<range> or one merge request (--diff=!<iid> or --mr=<iid>), not more".
// - the refusals naming `--diff=!<iid>` name both: "--unreviewed goes with --diff=!<iid> or --mr=<iid>",
//   "--diff=!<iid> and --mr=<iid> find their merge request's marks and name themselves: they take no --review-of,
//   --mr-title, --mr-source or --mr-target". `--unreviewed` with the bare `--mr` keeps "takes no --mr".
// - USAGE: after the two quoted lines add
//        yamt --mr=<iid> [--unreviewed] [--repo <path>]
//   the paragraph adds "--mr=<iid> is the same without quotes."; the flags list adds
//     --mr=<iid>        the same as --diff=!<iid>

// src-tauri/src/merge_request_lookup.rs (new): the terminal's `!<iid>` lookup, shared by both modes
/// The GitLab repository holding `folder`; Err: format!("{} is not in a git repository with a remote on a GitLab server", folder.display())
pub(crate) fn gitlab_repository_in(folder: &Path) -> Result<GitLabRepository, String>;
/// The terminal's one line for `reply` (exhaustive match, control characters as spaces via `range::without_controls`):
///   alreadyOpen   "!{iid} is already open in another yamt window."
///   preparing     "GitLab is still preparing the changes of !{iid}; try again in a moment."
///   notOpen       "!{iid} is not an open merge request of this repository's GitLab project."
///   noRemote      "No remote of this repository points to {project}, so !{iid} cannot be fetched."
///   fetchFailed   "Could not fetch !{iid}: {message}"
///   missingCommit "Commit {short_id} of !{iid} is not in the repository, even after fetching."
///   startFailed   "Could not start a window for !{iid}: {message}"
///   opened        "!{iid} opened in a new window."
///   glabMissing   "glab is not installed (not found on PATH)"
///   notLoggedIn   "glab is not logged in: {detail}"
///   failed        "glab failed: {message}"
pub(crate) fn refusal_line(reply: &OpenReply, iid: MergeRequestIid) -> String;

// src-tauri/src/range.rs
pub(crate) fn reviewed_folder(app_folder: &Path) -> PathBuf;   // app_folder.join(REVIEWED_FOLDER); manage_range_in uses it
/// The range window a merge request's changes open in: what the page's second yamt parses from `range_arguments`.
pub(crate) struct MergeRequestWindow { pub(crate) root: PathBuf, pub(crate) spec: RangeSpec, pub(crate) range_of: RangeOf }
impl MergeRequestWindow { pub(crate) fn of(range: RangeToOpen) -> Result<MergeRequestWindow, String>; }
//   range_of = RangeOf::MergeRequest { project: range.project, iid: range.iid.0, names: Some(range.names) }
/// `yamt --diff=!<iid>`: `prepare_open` as the page's `opened()` (glab on PATH, `<yamt_folder>/range`), before any
/// window or toolkit; then `run_range(root, spec, ai, start, range_of)`. A refusal is one line, exit 2.
pub(crate) fn run_merge_request(folder: &Path, iid: MergeRequestIid, ai: Ai, start: StartScreen) -> Ending;
fn merge_request_window(folder: &Path, glab: Option<&Glab>, iid: MergeRequestIid, range_dir: &Path)
    -> Result<MergeRequestWindow, String>;   // the testable part of run_merge_request

// src-tauri/src/window.rs
/// yamt's own folder in the user's data folder: `dirs::data_dir()` (the folder tauri's `data_dir()` names) joined "yamt".
/// Err: "no data folder: the system names none". `open_with_data_folder` uses it instead of `app.path().data_dir()`.
pub(crate) fn yamt_folder() -> Result<PathBuf, String>;

// src-tauri/src/unreviewed.rs (new)
/// `yamt --diff=!<iid> --unreviewed`: the whole list first, then each path and '\n' on stdout (nothing when none),
/// exit 0; a refusal `yamt: <line>` on stderr, exit 2, stdout empty; a reader gone (BrokenPipe) exits 0 quietly,
/// another write error is one line, exit 2.
pub(crate) fn print_unreviewed(folder: &Path, iid: MergeRequestIid) -> ExitCode;
/// gitlab_repository_in → merge_request_changes (no lock; refusal_line) → resolved.list() →
/// unreviewed_paths(reviewed_dir, &ReviewOf::MergeRequest { project: to_open.project, iid: iid.0 }, &range)
/// (errors by their Display).
fn unreviewed(folder: &Path, glab: Option<&Glab>, iid: MergeRequestIid, reviewed_dir: &Path) -> Result<Vec<String>, String>;
fn write_paths(out: &mut impl Write, paths: &[String]) -> io::Result<()>;

// src-tauri/src/lib.rs: parse first, then init_tracing with LevelFilter::OFF as the default for Invocation::Unreviewed
// (YAMT_LOG still applies), INFO for every other invocation; dispatch
//   MergeRequest { iid, repo, ai, start } => range::run_merge_request(&from_start_dir(repo), iid, ai, start).report()
//   Unreviewed { iid, repo }             => unreviewed::print_unreviewed(&from_start_dir(repo), iid)
```

`tests/glab/merge-requests/graphql-merge-request-99.json`: `{"data":{"project":{"mergeRequest":null}}}` (GitLab's
answer for an iid the project does not have, `[INFERENCE: GraphQL answers null for a missing iid, as the details query
reads it at open.rs:106-109]`); README's `merge-requests/` entry names it.

## Change

1. `window.rs`: `yamt_folder()`; `open_with_data_folder` uses it. `Cargo.toml`: `dirs.workspace = true`.
2. `args.rs` + `args/tests.rs`: `Window::MergeRequest(MergeRequestIid)`, `--unreviewed`, the `--ai` flag tracked apart
   from `YAMT_AI`, the refusals and `USAGE` above.
3. `merge_request_lookup.rs`: `gitlab_repository_in`, `refusal_line` (make `range::without_controls` `pub(crate)`).
4. `unreviewed.rs` + `unreviewed/tests.rs`: the flow above; `lib.rs`: tracing default after parse, dispatch.
5. **Window** — `range.rs`: `reviewed_folder`, `MergeRequestWindow::of`, `merge_request_window`, `run_merge_request`
   (prepare_open before the tauri app, so a refusal needs no display); `second_window.rs` test pins `of` against
   `range_arguments`.
6. `tests/cli.rs`, the scenario file and README line; `src-tauri/AGENTS.md` (args, `merge_request_lookup.rs`,
   `unreviewed.rs`, `range.rs`'s new functions, `window.rs` `yamt_folder`).

## Acceptance

- **Args** (`args/tests.rs`): `a_merge_request_number_opens_its_changes_window` (`--diff=!12` → `MergeRequest { iid 12,
  repo ".", ai Off, start Files }`; with `--repo p --mr --ai`; `YAMT_AI=1` → `ai On`);
  `unreviewed_with_a_merge_request_number_prints_its_paths` (with and without `--repo`; `YAMT_AI=1` ignored);
  `a_malformed_merge_request_number_is_refused` (`!`, `!0`, `!x`, `!-1`, `!12x`, `!4294967296`);
  `a_range_starting_with_a_bang_stays_a_range` (`--diff=!a..b`); `unreviewed_without_a_merge_request_is_refused`
  (alone, with `--diff`, `--diff=a..b`); `unreviewed_refuses_mr_and_ai_by_name`;
  `a_merge_request_number_takes_no_review_of_or_names` (both modes); `usage_names_the_merge_request_modes_quoted`.
- **Args, `--mr=<iid>`** (`args/tests.rs`): `mr_with_a_number_is_the_merge_request_number_without_quotes` (`--mr=12`
  and `--mr=12 --unreviewed` parse to the same `Invocation` as `--diff=!12` and `--diff=!12 --unreviewed`, with and
  without `--repo`; `--mr=12 --mr` = `--diff=!12 --mr`); `a_malformed_mr_number_is_refused` (`--mr=`, `--mr=0`,
  `--mr=x`, `--mr=!12`); `one_merge_request_or_range_only` (`--mr=12 --mr=13`, `--mr=12 --diff=!12`,
  `--mr=12 --diff=a..b`, `--mr=12 --diff` → the extended DIFF_TWICE text; existing tests asserting the old text move
  to the new one). `usage_names_the_merge_request_modes_quoted` also checks the `--mr=<iid>` line. The binary test
  `unreviewed_prints_the_files_not_marked_reviewed_one_per_line` also runs `--mr=12 --unreviewed`: same stdout.
- **Lookup** (`merge_request_lookup.rs` tests): `every_open_reply_has_its_terminal_line` (each variant's exact text);
  `a_line_holds_no_newline` (a `failed` message with `\n`); `a_folder_without_a_gitlab_remote_is_named`.
- **Unreviewed** (`unreviewed/tests.rs`, fake glab on `merge-requests`, `range-repo.sh`, a temp reviewed dir):
  `the_merge_request_s_files_not_marked_reviewed_are_listed_in_list_order` (two of !12's files marked through
  `ReviewedStore` with `ReviewOf::MergeRequest { "taskboard/taskboard", 12 }` → every other path of !12's list, in
  `range.entries()` order); `a_file_changed_since_its_mark_is_listed_again` (marks taken on `531ea52..feature~1` with
  !12's review: the files the last `feature` commit changed are listed — assert the literal paths you observe, the
  commits are fixed); `every_file_reviewed_lists_nothing`; `a_window_showing_the_merge_request_does_not_stop_it`
  (`PairLock` held in the range folder: same answer); `the_marks_are_read_never_written` (the review folder's files and
  bytes unchanged, none created when absent); `an_unknown_merge_request_is_refused_in_one_line` (!99, the `notOpen`
  line); `a_merged_merge_request_is_refused` (!15); `a_broken_marks_file_is_refused_by_name`;
  `without_glab_the_refusal_names_glab` (`glab: None`); `a_reader_gone_ends_quietly` (`write_paths` into a writer
  answering `BrokenPipe` → the caller exits 0, nothing on stderr); `paths_end_each_with_a_newline` (`write_paths`
  bytes).
- **Window** (`range/tests.rs`, `second_window.rs`): `a_merge_request_s_window_is_its_range_marks_and_names` (`merge_request_window`
  on !12 → root = the repository, spec `531ea52…..9c1ba3f…`, `RangeOf::MergeRequest { "taskboard/taskboard", 12,
  Some(names) }`); `a_merge_request_another_window_shows_is_refused_as_the_page_refuses_it` (`PairLock` held → the
  `alreadyOpen` line, no window); `the_terminal_s_merge_request_window_is_the_one_the_page_starts` (for a `RangeToOpen`,
  `MergeRequestWindow::of` equals the `Invocation::Range` fields `args::parse(range_arguments(..))` gives, both `Ai`).
- **Data folder** (`window.rs`): `the_yamt_folder_is_in_the_data_folder_tauri_names`
  (`tauri::test::mock_app().path().data_dir()` == `dirs::data_dir()`, and `yamt_folder()` = it joined `yamt`).
- **Binary** (`tests/cli.rs`, `#[cfg(target_os = "linux")]`; `HOME` and `XDG_DATA_HOME` temp, PATH with
  `scripts/fake-glab` first, `YAMT_FAKE_GLAB` = `tests/glab/merge-requests`, `YAMT_LOG` removed):
  `unreviewed_prints_the_files_not_marked_reviewed_one_per_line` (exact stdout, stderr empty, exit 0);
  `unreviewed_of_an_unknown_merge_request_is_one_stderr_line_and_exit_two` (stdout empty, stderr exactly one line
  starting `yamt: `); `unreviewed_without_a_merge_request_is_a_usage_error` (exit 2, usage on stderr).
- **Smoke** (paste the output): with `rr=$(mktemp -d)/rr; scripts/range-repo.sh "$rr"`, `HOME=$(mktemp -d)`,
  `PATH=$PWD/scripts/fake-glab:$PATH YAMT_FAKE_GLAB=$PWD/tests/glab/merge-requests`:
  `target/debug/yamt '--diff=!12' --unreviewed --repo "$rr"; echo "exit $?"` → !12's paths, `exit 0`;
  `'--diff=!99'` → one `yamt:` line, `exit 2`; and on a private display `just app-session start-app --name ufc
  --range '!12' --repo "$rr" --glab tests/glab/merge-requests`, then `shot --name ufc <file>.png` → the window's line
  reads `!12 Reminders before a card is due` and `feature → main` (the page's second window for !12 shows the same);
  `stop`.
- Commands: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p yamt-app`,
  `just arch-check`, `just deny`, `just mutants HEAD`.

## Skills

`skill://rust-conventions`, `skill://risk-register` (RK40, RK42, RK79), `skill://verification`.
