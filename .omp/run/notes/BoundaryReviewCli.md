# BoundaryReviewCli

Agent output (`agent://BoundaryReviewCli`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-02T21-01-30-430Z_01a2388f-fdbe-7633-94b9-2bd42c5fae5e/BoundaryReviewCli.md), collected 2026-12-03T10:04:56.514Z.

{
  "verdict": "pass",
  "checked": [
    "Ownership: all files in Owned except new merge_request_lookup/tests.rs (tests-file convention; Acceptance names it) and Cargo.lock (orchestrator's). PM1: yamt-app gains only `dirs` (plan §2 #206).",
    "Data folder has one source: window.rs:127 `yamt_folder()` is used by open_with_data_folder, run_merge_request and print_unreviewed. No `app.path().data_dir()` call remains outside its pinning test.",
    "State: the CLI only reads marks via yamt_reviewed::unreviewed_paths (one reviewed rule, #205). ReviewedStore stays the only writer (state.md 66). The terminal uses the page's prepare_open, range_folder, Glab::find.",
    "Contract matches the brief: Invocation variants, refusal texts, USAGE lines, gitlab_repository_in/refusal_line, MergeRequestWindow::of, yamt_folder, print_unreviewed. New DIFF_TWICE text in tests and AGENTS.md:1.",
    "Accepted: refusal order (contract sets none); `!+12` (one merge_request_number with --review-of); unreachable invocation() arm (match needs it); range↔lookup edge (brief-made); page's lock race.",
    "Comments follow CP1/CP2 (Seen: --help wins; FakeGitLab cites README for ETXTBSY). refusal_line, log_default, unreviewed() have no wildcard arms. The one missed mutant is killed by a cli test."
  ],
  "findings": [
    {
      "file": "src-tauri/src/args.rs",
      "line": 333,
      "severity": "should",
      "rule_id": "RS6",
      "problem": "args.rs grows from about 330 lines to 480, past the 400-line limit (RS6). args/tests.rs (725) and range/tests.rs (509) were already over and grew further. Each new flag will keep adding to one ever-larger parser file.",
      "fix": "Move the window flags (`Window`, `merge_request_number`, the `--diff=`/`--mr=` constants) into `args/window.rs`. Put the new merge-request parse tests in `args/tests/merge_request.rs`, the way merge_requests/tests/ is split."
    },
    {
      "file": "src-tauri/src/merge_request_lookup/tests.rs",
      "line": 115,
      "severity": "should",
      "problem": "FakeGitLab and `pub(crate) in_this_repository` live in lookup's tests, which use neither. range/ and unreviewed/ tests import them from that unrelated module. This is a third in-crate in_this_repository copy (merge_requests/tests.rs:176, review/tests.rs:268), and MERGE_REQUEST_12 is copied in range/tests.rs and unreviewed/tests.rs.",
      "fix": "Move FakeGitLab, the !12 spec constant and a private in_this_repository into a crate-level `#[cfg(test)] mod fake_gitlab;` beside mock_window.rs, and import them from there in range/ and unreviewed/ tests."
    },
    {
      "file": "src-tauri/src/range/tests.rs",
      "line": 31,
      "severity": "should",
      "problem": "Lines 31, 32 and 162 still spell `app_folder(..).join(REVIEWED_FOLDER)`. AGENTS.md now says `reviewed_folder` is the one place `reviewed/` is named, so the doc is wrong and the path rule has a second copy.",
      "fix": "Use `reviewed_folder(&app_folder(..))` at range/tests.rs:31, 32 and 162."
    },
    {
      "file": "src-tauri/AGENTS.md",
      "line": 1,
      "severity": "should",
      "problem": "Line 1 still says \"`--ai` is accepted with every mode\", but `--unreviewed` now refuses `--ai`. Line 9 contradicts line 1, and a reader trusting line 1 gets the args rules wrong.",
      "fix": "Change it to \"`--ai` is accepted with every mode but `--unreviewed`\"."
    },
    {
      "file": "src-tauri/src/args.rs",
      "line": 254,
      "severity": "nit",
      "problem": "The doc on `with_range` says \"when `text` is `!`\", but the code checks that the text starts with `!` and holds no `..`. Nothing else gets harder.",
      "fix": "Reword it to \"a merge request when `text` starts with `!` and holds no `..`, else a range\"."
    },
    {
      "file": "src-tauri/src/unreviewed.rs",
      "line": 57,
      "severity": "nit",
      "problem": "`ending_after_writing` builds the same quiet `Ending` in two arms (Ok and BrokenPipe). Nothing else gets harder.",
      "fix": "Give the write error that is not BrokenPipe its own failure arm, and return one quiet `Ending` from a single arm for `Ok(())` and BrokenPipe."
    }
  ]
}
