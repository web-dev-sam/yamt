# MrLaunchShellBoundary

Agent output (`agent://MrLaunchShellBoundary`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-08T10-48-16-838Z_01a25544-b8c6-745e-8a78-20f31eda65ef/MrLaunchShellBoundary.md), collected 2026-12-08T12:24:50.692Z.

{
  "verdict": "fail",
  "checked": [
    "Ownership: all touched files are Owned or accepted grants (8 merge_requests readers, Some→Ok only; arch-check.sh, graphics.rs, start_environment.rs, login_path.rs). bindings.ts is regenerated (PM4).",
    "Dependencies: yamt-app gains no yamt-* crate (PM1); merge-requests lost GitLabProject, project()→repository(). New edges last_project→merge_requests::NoProject and compare→last_project make no cycle.",
    "Contract as in the brief: StartedBy, LAST_PROJECT_FLAG, LastProject in every match, parse/run_compare/open_with_data_folder/start_script/manage_compare_in signatures, manage→Option<PathBuf>, GitLabProject/NoProject serde shape, set_ai.",
    "One writer: only last_project::remember writes the last-project file (from merge, manage_range_in, manage_compare_in). Settings read once at window start; MergeRequestState.ai is gone. state.md rows are for the docs keeper.",
    "Accepted deviations: RS17 (no disallowed_methods configured), stdout to a temp file, the unsafe moved to start_environment.rs (arch-check counts one there), macOS lines left to CI.",
    "Comments OK: SAFETY line, XDG test note and wry note (CP1), arch-check header (CP4). Bundle files match the brief: yamt.desktop Exec has --last-project, no MimeType; Info.plist has only LSEnvironment."
  ],
  "findings": [
    {
      "file": "src-tauri/src/start_environment.rs",
      "line": 7,
      "severity": "block",
      "rule_id": "PM1",
      "problem": "`set_before_any_thread` is a safe `pub(crate)` fn that is sound only if no other thread exists. Before, any new `set_var` needed `unsafe` and arch-check caught it; now a call from a Tauri worker passes every detector, yet AGENTS.md says the callers are 'graphics.rs and login_path.rs only; arch-check'.",
      "fix": "Add an arch-check step that fails when `set_before_any_thread` appears in any .rs file other than start_environment.rs, graphics.rs and login_path.rs."
    },
    {
      "file": "src-tauri/AGENTS.md",
      "line": 1,
      "severity": "should",
      "problem": "Stale or garbled: the range.rs entry still says `merge_requests::manage` gets 'the window's `ai`'; merge_requests.rs is described twice; the open_with_data_folder sentence sits inside run_compare's text, so the 'it reads `folder`'s remotes' after it points at the wrong subject. The next reader gets the wrong contract.",
      "fix": "Remove 'with the window's `ai`', merge the two manage descriptions, and move the open_with_data_folder sentence after run_compare's 'ends with exit 0 and no message'."
    },
    {
      "file": "src-tauri/src/login_path.rs",
      "line": 11,
      "severity": "should",
      "rule_id": "vision-2",
      "problem": "The marker texts exist twice: in START_MARKER/END_MARKER and as literals inside PRINT_PATH (a test pins the constants to the literals). Changing one marker leaves the shell printing markers the parser never looks for, and only the slow fake-shell test would notice.",
      "fix": "Build the command from the constants once (`format!(\"printf '%s%s%s' {START_MARKER} \\\"$PATH\\\" {END_MARKER}\")` in run_shell) and drop the assert_eq on the constants' text."
    },
    {
      "file": "src-tauri/src/merge_requests/project.rs",
      "line": 14,
      "severity": "should",
      "problem": "This new `NoProject` shares its name and its file name `project.rs` with yamt-merge-requests' private `NoProject` (NotLoggedIn/Failed, crates/merge-requests/src/project.rs:48). Both appear side by side in the AGENTS.md files, so grepping 'NoProject' leads to two unrelated enums as more GitLab code is added.",
      "fix": "Keep the IPC name and have the orchestrator rename the crate-private enum (e.g. `ProjectRefusal`) in the next merge-requests slice."
    },
    {
      "file": "src-tauri/src/second_window.rs",
      "line": 43,
      "severity": "should",
      "problem": "`range_arguments` became `pub(crate)` only for `show_diff_passes_no_ai_flag` in merge_requests/tests.rs. second_window's own test already proves it: `args::parse(range_arguments(..))` must equal a Range, and `--ai` is now an unknown argument. The result is an extra export and a second copy.",
      "fix": "Keep `range_arguments` private and delete the merge_requests test, or move its assertion into second_window.rs's tests module."
    },
    {
      "file": "src-tauri/src/args.rs",
      "line": 64,
      "severity": "should",
      "rule_id": "CP1",
      "problem": "The `-psn_` doc states an external fact about macOS (Gatekeeper's Open adds a process serial number) without a source, so a later reader cannot check whether the skip is still needed.",
      "fix": "Append the sources the brief cites (SO 52687788, clap #1608) to the doc line."
    },
    {
      "file": "src-tauri/src/lib.rs",
      "line": 24,
      "severity": "should",
      "problem": "`#[cfg(any(target_os = \"macos\", test))] mod login_path` also compiles in Windows test builds. There nothing calls `login_shell_path`/`run_shell` (their callers are macOS-only or cfg(unix)), and the tests' `PathBuf`, `TempDir`, `WAIT` and `TEXT_FILE_BUSY_TRIES` are unused, so Windows CI's `just test` prints dead-code and unused-import warnings.",
      "fix": "Use `#[cfg(any(target_os = \"macos\", all(test, unix)))]` for the module."
    },
    {
      "file": "src-tauri/src/args.rs",
      "line": 321,
      "severity": "nit",
      "problem": "The name `took_launcher_mark` hides its second job, counting every other argument into `other_arguments`, so a reader of `parse` misses where 'alone' is decided. Nothing gets harder beyond that.",
      "fix": "Rename it to `note_launcher_argument` and say in its doc line that it counts the rest."
    }
  ]
}
