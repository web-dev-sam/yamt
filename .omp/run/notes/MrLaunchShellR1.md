# MrLaunchShellR1

Agent output (`agent://MrLaunchShellR1`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-08T10-48-16-838Z_01a25544-b8c6-745e-8a78-20f31eda65ef/MrLaunchShellR1.md), collected 2026-12-08T12:39:01.043Z.

{
  "summary": "I fixed all ten findings. Second windows now start without YAMT_LAUNCHER, and the playground task no longer passes `--ai`. arch-check now fails when `set_before_any_thread` is called outside start_environment.rs, graphics.rs and login_path.rs. Two pure functions, `asks_login_shell` (launcher starts only) and `login_shell` (SHELL or zsh), are unit-tested. The shell command is built from the marker constants. The crate's enum is now `ProjectRefusal`. `range_arguments` is private again, a test covers the relative-folder case and both AGENTS.md files are updated.",
  "files_changed": [
    "src-tauri/src/lib.rs",
    "src-tauri/src/login_path.rs",
    "src-tauri/src/second_window.rs",
    "src-tauri/src/merge_requests/tests.rs",
    "src-tauri/AGENTS.md",
    "scripts/arch-check.sh",
    "crates/merge-requests/src/project.rs",
    "crates/merge-requests/AGENTS.md",
    ".vscode/tasks.json"
  ],
  "tests_added": [
    {
      "name": "second_window::tests::a_second_yamt_is_a_command_start_whatever_started_this_one",
      "proves": "#2676: the Command `second_yamt` builds has YAMT_LAUNCHER removed (get_envs shows (LAUNCHER_VAR, None))"
    },
    {
      "name": "login_path::tests::only_a_launcher_start_asks_the_login_shell",
      "proves": "#2678: Launcher → true, Command → false; an inverted guard fails"
    },
    {
      "name": "login_path::tests::the_login_shell_is_shell_when_set_and_not_empty_else_zsh",
      "proves": "#2678: SHELL is used when set and not empty; an empty or unset SHELL falls back to /bin/zsh"
    },
    {
      "name": "merge_requests::tests::a_relative_folder_without_a_gitlab_remote_is_named_from_the_working_directory",
      "proves": "#2679: not_on_gitlab(\"rel\") reports current_dir().join(\"rel\") as lossy text, so removing std::path::absolute fails it"
    },
    {
      "name": "second_window::tests::the_second_yamt_is_asked_for_the_range_in_its_repository_with_the_windows_marks_and_names (extended)",
      "proves": "#2672: the old merge_requests test's assertion moved here: range_arguments holds no `--ai`. The duplicate test is deleted and range_arguments is private"
    }
  ],
  "smoke_evidence": [
    {
      "command": "cargo clippy --workspace --all-targets --features yamt-app/bindings -- -D warnings",
      "observed": "Finished `dev` profile [unoptimized + debuginfo] target(s) in 37.60s (no warnings)"
    },
    {
      "command": "env GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1 cargo nextest run -p yamt-app -p yamt-merge-requests",
      "observed": "Summary [   7.486s] 677 tests run: 677 passed, 50 skipped"
    },
    {
      "command": "cargo nextest run -p yamt-app -E 'test(/launcher|login_shell|relative_folder|command_start|asked_for_the_range/)'",
      "observed": "PASS only_a_launcher_start_asks_the_login_shell; PASS the_login_shell_is_shell_when_set_and_not_empty_else_zsh; PASS a_relative_folder_without_a_gitlab_remote_is_named_from_the_working_directory; PASS a_second_yamt_is_a_command_start_whatever_started_this_one; 11 tests run: 11 passed"
    },
    {
      "command": "scripts/arch-check.sh",
      "observed": "arch-check: ok"
    },
    {
      "command": "temporarily appended `fn bad() { crate::start_environment::set_before_any_thread(\"A\", \"b\"); }` to second_window.rs, then scripts/arch-check.sh; the file restored afterwards",
      "observed": "src-tauri/src/second_window.rs:316:fn bad() { ... } / arch-check: `set_before_any_thread` is called only from graphics.rs and login_path.rs / exit=1"
    },
    {
      "command": "cargo fmt --all",
      "observed": "clean; git status lists only the 9 owned files"
    }
  ],
  "mutation": {
    "command": "just mutants HEAD → Found 26 mutants; 26 mutants tested in 5m: 2 missed, 7 caught, 17 unviable",
    "survivors": [
      "src-tauri/src/login_path.rs:34 take_login_shell_path → Ok(String::new()) — wiring: macOS-only cfg chain login_shell → login_shell_path → set_before_any_thread, no decision; its parts are tested; no macOS smoke here",
      "src-tauri/src/login_path.rs:34 take_login_shell_path → Ok(\"xyzzy\".into()) — wiring: same reason as above"
    ]
  },
  "acceptance_not_run": [
    "A macOS build or smoke of the launcher start was not run: no macOS SDK here (cargo clippy --target aarch64-apple-darwin fails in objc2-exception-helper's cc step: 'unrecognized command-line option -arch'). The Windows cross clippy also fails, in tauri-winres: NotAttempted(\"llvm-rc\")."
  ],
  "deviations_from_brief": [
    "#2668: no committed test for the new arch-check step's failing path. arch-check.sh has no test harness (its `unsafe` step has none either), so the failing path was shown by hand (smoke_evidence) instead.",
    "#2671: renamed with `sed 's/\\bNoProject\\b/ProjectRefusal/g'` on crates/merge-requests/src/project.rs and crates/merge-requests/AGENTS.md, because rust-analyzer is not installed for the toolchain (lsp rename failed). No other crate file names the type; clippy and tests pass.",
    "AGENTS.md (src-tauri) edited with exact-match Python string replacements, because the file is one very long line per paragraph. Each replacement was checked to match exactly once.",
    "login_path.rs: removed the now-redundant #[cfg(unix)] on its test helpers and tests (the module is compiled only on macOS or in Unix tests). The marker-text literals stay in the path_between_markers tests as test data.",
    "src-tauri/AGENTS.md also now records second_yamt/env_remove and asks_login_shell/login_shell/the marker constants, which the fixes introduced."
  ],
  "open_risks": [
    {
      "location": "src-tauri/src/lib.rs:65, src-tauri/src/login_path.rs:31-38",
      "risk": "The macOS-only lines were not compiled here (no macOS SDK). By reading: StartedBy is Copy, and SHELL_VAR, PATH_VAR and SHELL_WAIT are all used under macOS. macOS CI is the first compile."
    },
    {
      "location": "src-tauri/src/second_window.rs:37",
      "risk": "The env_remove is proven on the built Command only. That a second window on macOS no longer runs the login shell is [INFERENCE] (lib.rs reads the variable through started_by)."
    }
  ]
}
