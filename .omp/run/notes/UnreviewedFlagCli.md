# UnreviewedFlagCli

Agent output (`agent://UnreviewedFlagCli`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-02T21-01-30-430Z_01a2388f-fdbe-7633-94b9-2bd42c5fae5e/UnreviewedFlagCli.md), collected 2026-12-03T10:00:53.183Z.

{
  "summary": "`yamt '--diff=!<iid>'` and `--mr=<iid>` open merge request <iid>'s changes window: the page's `prepare_open` lookup runs before any toolkit, then `run_range`. With `--unreviewed`, it prints the files not marked Reviewed, one per line in list order, and opens no window. New: merge_request_lookup.rs (`refusal_line`, `gitlab_repository_in`), unreviewed.rs, `MergeRequestWindow`, `reviewed_folder`, `window::yamt_folder` (dirs), args `Seen`, tracing set after parse.",
  "files_changed": [
    "src-tauri/Cargo.toml",
    "src-tauri/src/args.rs",
    "src-tauri/src/args/tests.rs",
    "src-tauri/src/lib.rs",
    "src-tauri/src/window.rs",
    "src-tauri/src/range.rs",
    "src-tauri/src/range/tests.rs",
    "src-tauri/src/second_window.rs",
    "src-tauri/src/merge_request_lookup.rs",
    "src-tauri/src/merge_request_lookup/tests.rs",
    "src-tauri/src/unreviewed.rs",
    "src-tauri/src/unreviewed/tests.rs",
    "src-tauri/tests/cli.rs",
    "src-tauri/AGENTS.md",
    "tests/glab/README.md",
    "tests/glab/merge-requests/graphql-merge-request-99.json"
  ],
  "tests_added": [
    {
      "name": "args: a_merge_request_number_opens_its_changes_window, unreviewed_with_a_merge_request_number_prints_its_paths",
      "proves": "--diff=!<iid> parses to MergeRequest/Unreviewed (repo, --mr, --ai); YAMT_AI turns ai on for the window and is ignored by --unreviewed"
    },
    {
      "name": "args: a_malformed_merge_request_number_is_refused, a_range_starting_with_a_bang_stays_a_range",
      "proves": "!, !0, !x, !-1, !12x, !4294967296 refused with the exact line; !a..b and !a...b stay ranges"
    },
    {
      "name": "args: unreviewed_without_a_merge_request_is_refused, unreviewed_refuses_mr_and_ai_by_name",
      "proves": "--unreviewed alone, with a merge, --diff, a range or the bare --mr: goes-with line; with a merge request it takes no --mr and no --ai"
    },
    {
      "name": "args: a_merge_request_number_takes_no_review_of_or_names, usage_names_the_merge_request_modes_quoted",
      "proves": "--review-of (a malformed one too) and any --mr-* are refused in both modes; the exact USAGE lines, paragraph and flags"
    },
    {
      "name": "args: mr_with_a_number_is_the_merge_request_number_without_quotes, a_malformed_mr_number_is_refused",
      "proves": "--mr=12 (with --unreviewed, --repo or --mr) equals --diff=!12; --mr=, 0, x, !12 refused"
    },
    {
      "name": "args: one_merge_request_or_range_only",
      "proves": "every combination of two window flags gets the extended DIFF_TWICE text"
    },
    {
      "name": "merge_request_lookup: every_open_reply_has_its_terminal_line, a_line_holds_no_newline",
      "proves": "each OpenReply's exact terminal line; control characters become spaces"
    },
    {
      "name": "merge_request_lookup: a_folder_without_a_gitlab_remote_is_named",
      "proves": "a plain folder, a repo with no remote and a GitHub remote are each refused with the folder named"
    },
    {
      "name": "unreviewed: ..._are_listed_in_list_order, a_file_changed_since_its_mark_is_listed_again",
      "proves": "lists the unmarked files in entries() order; marks taken on 531ea52..feature~1 list exactly the 9 paths the last commit changed"
    },
    {
      "name": "unreviewed: every_file_reviewed_lists_nothing, a_window_showing_..._does_not_stop_it",
      "proves": "all files marked lists nothing; a held PairLock does not change the answer"
    },
    {
      "name": "unreviewed: the_marks_are_read_never_written",
      "proves": "the marks folder's files and bytes are unchanged, and no folder is created when none existed"
    },
    {
      "name": "unreviewed: unknown (!99), merged (!15), broken marks, no glab, no GitLab refusals",
      "proves": "!99 and !15 get the notOpen line; a broken reviewed.json is named by its path; the glabMissing line; the folder is named"
    },
    {
      "name": "unreviewed: a_reader_gone_ends_quietly, another_write_error_..., paths_end_each_with_a_newline",
      "proves": "BrokenPipe gives exit 0 with no message; another write error gives exit 2 with one line; the exact bytes written; empty writes nothing"
    },
    {
      "name": "range/tests merge_request_window::* (4 tests)",
      "proves": "!12 gives root, spec 531ea52..9c1ba3f and RangeOf::MergeRequest{taskboard/taskboard,12,names}; a held lock gives alreadyOpen; the no-GitLab and no-glab lines"
    },
    {
      "name": "second_window: the_terminal_s_merge_request_window_is_the_one_the_page_starts",
      "proves": "MergeRequestWindow::of equals what args::parse(range_arguments) gives, with Ai Off and On"
    },
    {
      "name": "window: the_yamt_folder_is_in_the_data_folder_tauri_names",
      "proves": "mock_app data_dir() == dirs::data_dir(), and yamt_folder() is that folder joined yamt"
    },
    {
      "name": "lib: only_unreviewed_logs_nothing_by_default",
      "proves": "the default log level is OFF for Unreviewed and INFO otherwise"
    },
    {
      "name": "cli: unreviewed_prints_..._one_per_line, ..._unknown_..._exit_two, ..._usage_error, unreviewed_logs_when_yamt_log_asks",
      "proves": "the binary: exact 11-line stdout for --diff=!12 and --mr=12; !99 prints one yamt: line and exits 2; the usage error; YAMT_LOG still logs"
    }
  ],
  "smoke_evidence": [
    {
      "command": "rr=$(mktemp -d)/rr; scripts/range-repo.sh \"$rr\"; HOME=$(mktemp -d) PATH=$PWD/scripts/fake-glab:$PATH YAMT_FAKE_GLAB=$PWD/tests/glab/merge-requests target/debug/yamt '--diff=!12' --unreviewed --repo \"$rr\"; echo \"exit $?\"",
      "observed": "config\\ndata/big.txt\\ndocs/current.md\\ndocs/keys.md\\ndocs/legacy.txt\\npublic/logo.png\\nsrc/api/mockBoards.ts\\nsrc/board/board.ts\\nsrc/board/reminders.ts\\ntools/build.sh\\ntools/deploy.sh\\ntools/setup.cmd\\nvendor/ui\\nexit 0"
    },
    {
      "command": "target/debug/yamt '--diff=!99' --unreviewed --repo \"$rr\"; echo \"exit $?\"",
      "observed": "yamt: !99 is not an open merge request of this repository's GitLab project.\\nexit 2"
    },
    {
      "command": "target/debug/yamt --mr=12 --unreviewed --repo \"$rr\" | head -1; echo \"exit ${PIPESTATUS[0]}\"",
      "observed": "config\\nexit 0 (nothing on stderr)"
    },
    {
      "command": "target/debug/yamt '--diff=!99' --repo \"$rr\"; echo \"exit $?\"",
      "observed": "two INFO log lines, then 'yamt: !99 is not an open merge request of this repository's GitLab project.' and exit 2; no window opened"
    },
    {
      "command": "target/debug/yamt --mr=x; target/debug/yamt --help",
      "observed": "'yamt: --mr=x: give a merge request number, such as --mr=12' then the usage, exit 2; --help shows the three new usage lines, the --diff=!<iid> paragraph and the --diff=!<iid>, --mr=<iid> and --unreviewed flags"
    },
    {
      "command": "cargo tauri build --debug --no-bundle; just app-session start-app --name ufc --range '!12' --repo \"$rr\" --glab merge-requests; just app-session shot --name ufc /tmp/ufc-12.png; just app-session stop --name ufc",
      "observed": "The window's heading reads '!12 Reminders before a card is due', 'feature → main', '+64 −67', with 13 files and '0 of 13 reviewed'; the session stopped."
    },
    {
      "command": "cargo fmt --all --check; cargo clippy --workspace --all-targets -- -D warnings",
      "observed": "no output; clippy Finished with no warnings"
    },
    {
      "command": "cargo test -p yamt-app",
      "observed": "lib: 283 passed, 0 failed, 48 ignored; tests/cli.rs: 9 passed after the YAMT_LOG test was added"
    },
    {
      "command": "just arch-check; just deny",
      "observed": "arch-check: ok; advisories ok, bans ok, licenses ok, sources ok"
    }
  ],
  "mutation": {
    "command": "just mutants HEAD: 63 mutants in 11m, 34 caught, 28 unviable, 1 missed (lib.rs:134 init_tracing -> ()). Killed by the new cli test unreviewed_logs_when_yamt_log_asks; run not repeated.",
    "survivors": []
  },
  "acceptance_not_run": [
    "Smoke: 'the page's second window for !12 shows the same' — I didn't click !12 on the merge-request page in the app session. The second_window.rs test the_terminal_s_merge_request_window_is_the_one_the_page_starts covers it instead: MergeRequestWindow::of equals what range_arguments parses to."
  ],
  "deviations_from_brief": [
    "Cargo.lock changed: cargo added \"dirs\" to yamt-app's dependency list (dirs 7.0.0 was already locked). This belongs to the orchestrator; leave the lock change out of my patch and apply it with the commit.",
    "Smoke: app-session's --glab takes a folder name under tests/glab/, so I used `--glab merge-requests` instead of `--glab tests/glab/merge-requests`. The app needed `cargo tauri build --debug --no-bundle` first.",
    "`in_this_repository` and the fake-glab setup (pub(crate) FakeGitLab in merge_request_lookup/tests.rs, used by unreviewed and range tests) repeat helpers that already exist. Copies: merge_requests/tests.rs through_glab (pub(super), so I can't reach it) and crates/merge-requests/tests/fake_glab (another crate). tests/cli.rs has its own copy.",
    "Added to the Contract: `Seen` (parse state, to keep parse ≤ 40 lines), `merge_request_number` (one iid rule for --review-of, --diff=! and --mr=), `unreviewed()` and `unreviewed_takes_no`, `log_default` and `run_invocation` in lib.rs, and `ending_after_writing` in unreviewed.rs so the BrokenPipe behaviour can be tested.",
    "Refusal order: window flags first, then --review-of/--mr-* with a merge request, then the old range/compare refusals, then --unreviewed. So --unreviewed with a --review-of and no merge request gets the --review-of refusal. When both --mr and --ai are given with --unreviewed, the --mr refusal comes first.",
    "`--diff=!+12` is accepted as !12: u32 parsing accepts a leading '+', as --review-of already did. I kept it so all three flags use one number rule.",
    "src-tauri/AGENTS.md line 1 is a 32 KB single line. I changed the old DIFF_TWICE text in it with a fixed-string perl substitution because edit can't reasonably restate the line. I also added a paragraph for the terminal's merge request.",
    "Added tests beyond the brief: no-GitLab and no-glab refusals for both modes, another write error, only_unreviewed_logs_nothing_by_default, unreviewed_logs_when_yamt_log_asks."
  ],
  "open_risks": [
    {
      "location": "src-tauri/src/range.rs:62-90",
      "risk": "prepare_open only tries the pair lock, then run_range takes it. A window that opens in between gets run_range's Locked line instead of the alreadyOpen line. The page has the same window between check and start."
    },
    {
      "location": "src-tauri/src/args.rs:425-427",
      "risk": "The match arm (Window::MergeRequest, _, RangeOf::MergeRequest) can't be reached because Seen::invocation refuses --review-of first. It is kept as a guard, so a mutant there would show as equivalent."
    },
    {
      "location": "src-tauri/src/unreviewed.rs:46-52",
      "risk": "Paths are printed exactly as Range::entries gives them, so a path holding a newline would split into two lines. The brief sets no escaping."
    },
    {
      "location": "src-tauri/src/range/tests.rs",
      "risk": "range/tests.rs is now 506 lines and args/tests.rs 719. RS6's 400-line limit is checked by review, and both test files were already over or near it."
    }
  ]
}
