# MrLaunchShell

Agent output (`agent://MrLaunchShell`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-08T10-48-16-838Z_01a25544-b8c6-745e-8a78-20f31eda65ef/MrLaunchShell.md), collected 2026-12-08T12:21:03.798Z.

{
  "summary": "Launcher start: parse(args, StartedBy) with -psn_ skipping, --last-project alone, no-arg Launcher → LastProject; YAMT_LAUNCHER read once. GitLabProject{none{why}|found} + NoProject in the shell; MergeRequestState.gitlab is Result. last_project.rs remember/launcher_folder, written by merge, range, compare (manage_compare_in). AI = settings switch read once in open_with_data_folder; set_ai command; --ai/YAMT_AI gone. Bundle files (yamt.desktop, Info.plist). macOS login-shell PATH (login_path.rs) via the single unsafe in start_environment.rs.",
  "files_changed": [
    "crates/merge-requests/src/lib.rs",
    "crates/merge-requests/src/detect.rs",
    "crates/merge-requests/tests/detect.rs",
    "crates/merge-requests/AGENTS.md",
    "scripts/arch-check.sh",
    "src-tauri/AGENTS.md",
    "src-tauri/Info.plist",
    "src-tauri/yamt.desktop",
    "src-tauri/tauri.conf.json",
    "src-tauri/tests/cli.rs",
    "src-tauri/src/lib.rs",
    "src-tauri/src/args.rs",
    "src-tauri/src/args/window.rs",
    "src-tauri/src/args/tests.rs",
    "src-tauri/src/args/tests/merge_request.rs",
    "src-tauri/src/window.rs",
    "src-tauri/src/start_script.rs",
    "src-tauri/src/range.rs",
    "src-tauri/src/range/tests.rs",
    "src-tauri/src/ai.rs",
    "src-tauri/src/compare.rs",
    "src-tauri/src/merge_requests.rs",
    "src-tauri/src/merge_requests/project.rs",
    "src-tauri/src/merge_requests/tests.rs",
    "src-tauri/src/merge_requests/description.rs",
    "src-tauri/src/merge_requests/discussion_thread.rs",
    "src-tauri/src/merge_requests/discussions.rs",
    "src-tauri/src/merge_requests/job_logs.rs",
    "src-tauri/src/merge_requests/links.rs",
    "src-tauri/src/merge_requests/list.rs",
    "src-tauri/src/merge_requests/people.rs",
    "src-tauri/src/merge_requests/pictures.rs",
    "src-tauri/src/second_window.rs",
    "src-tauri/src/reviewed/tests.rs",
    "src-tauri/src/settings.rs",
    "src-tauri/src/commands.rs",
    "src-tauri/src/graphics.rs",
    "src-tauri/src/last_project.rs",
    "src-tauri/src/login_path.rs",
    "src-tauri/src/start_environment.rs"
  ],
  "tests_added": [
    {
      "name": "args::tests::no_arguments_merge_unless_launch_services_started_yamt",
      "proves": "[] + Command → Merge{.}; [] + Launcher → LastProject"
    },
    {
      "name": "args::tests::the_last_project_flag_opens_the_last_project_alone",
      "proves": "--last-project alone → LastProject; with --mr/--diff/--repo p/--diff=!12 in either order refused; --help/--version still win"
    },
    {
      "name": "args::tests::a_process_serial_number_is_ignored",
      "proves": "-psn_ skipped (Launcher → LastProject, Command → Merge, with --diff → Compare), but kept as --repo's value"
    },
    {
      "name": "args::tests::arguments_win_over_the_launcher_variable",
      "proves": "any argument with Launcher parses as with Command"
    },
    {
      "name": "args::tests::the_ai_flag_is_an_unknown_argument",
      "proves": "--ai alone, with --diff, with --unreviewed → unknown argument --ai"
    },
    {
      "name": "args::tests::the_usage_names_last_project_and_no_ai",
      "proves": "usage synopsis + option line for --last-project; no --ai, no YAMT_AI"
    },
    {
      "name": "args::tests::the_desktop_entry_starts_the_last_project",
      "proves": "tauri.conf.json names yamt.desktop; template keeps tauri-cli 2.13.0 lines with Exec={{exec}} --last-project, no MimeType"
    },
    {
      "name": "tests::the_macos_bundle_marks_a_launch_services_start",
      "proves": "bundle.macOS.infoPlist = Info.plist; LSEnvironment has YAMT_LAUNCHER=1 and PATH starting /opt/homebrew/bin"
    },
    {
      "name": "tests::only_a_set_launcher_variable_is_a_launch_services_start",
      "proves": "unset/empty YAMT_LAUNCHER → Command, set → Launcher"
    },
    {
      "name": "tests::in_a_data_folder::a_launcher_start_opens_the_root_the_last_merge_remembered",
      "proves": "in a child with XDG_DATA_HOME: nothing → NotRemembered; merge's root remembered → launcher opens it"
    },
    {
      "name": "last_project::tests::a_launcher_start_opens_the_remembered_folder_or_says_why",
      "proves": "nothing/broken → NotRemembered; removed folder → FolderGone{text}; existing → Ok"
    },
    {
      "name": "last_project::tests::a_non_utf8_root_is_not_remembered",
      "proves": "a non-UTF-8 root leaves the previous root in place"
    },
    {
      "name": "merge_requests::tests::a_folder_without_a_gitlab_remote_answers_why",
      "proves": "found → {found, repository}; plain repo → {none, why:{notOnGitLab, folder:<absolute>}}; open/list keep NO_PROJECT"
    },
    {
      "name": "merge_requests::tests::a_launcher_start_without_a_project_answers_not_remembered",
      "proves": "Err(NotRemembered)/Err(FolderGone) reach the window as none{why}; open answers NO_PROJECT"
    },
    {
      "name": "merge_requests::tests::show_diff_passes_no_ai_flag",
      "proves": "range_arguments never holds --ai (7 arguments)"
    },
    {
      "name": "compare::tests::a_compare_window_remembers_only_a_found_project",
      "proves": "plain repo → no last-project file; GitLab repo subfolder → its root remembered; title COMPARE_TITLE"
    },
    {
      "name": "range::tests::a_range_window_remembers_its_root",
      "proves": "manage_range_in writes the range's root as last project"
    },
    {
      "name": "start_script::tests::the_start_script_marks_ai_only_for_a_range_window_with_ai_on",
      "proves": "data-ai only for (Range, On); not range+off, compare+on, merge+on"
    },
    {
      "name": "login_path::tests (marker parse + the_login_shell_s_path_is_what_it_prints_after_its_own_noise)",
      "proves": "marker parse with noise, missing markers, empty value; full -i -l -c run through a fake shell"
    },
    {
      "name": "login_path::tests::a_shell_that_fails_prints_no_markers_or_hangs_leaves_the_path_alone",
      "proves": "exit≠0, no markers, timeout (killed in 200 ms), missing shell → Err with why; output file removed"
    }
  ],
  "smoke_evidence": [
    {
      "command": "cargo test -p yamt-app -p yamt-merge-requests (3 runs)",
      "observed": "test result: ok. 296 passed; 0 failed; 48 ignored (lib), all other binaries ok, three times in a row"
    },
    {
      "command": "cargo clippy --workspace --all-targets -- -D warnings; cargo fmt --all --check",
      "observed": "Finished `dev` profile … (no warnings); fmt no output"
    },
    {
      "command": "just arch-check",
      "observed": "arch-check: ok"
    },
    {
      "command": "cargo run -q -p yamt-app -- --ai; echo exit=$?",
      "observed": "yamt: unknown argument --ai\\nusage: yamt [--repo <path>] … yamt --last-project …\\nexit=2"
    },
    {
      "command": "cargo run -q -p yamt-app -- --help | grep -n -- '--last-project\\|--ai\\|YAMT_AI'",
      "observed": "9:       yamt --last-project\\n28:  --last-project    open the merge-request page of the last repository a yamt window opened; the desktop's app (no --ai, no YAMT_AI lines)"
    },
    {
      "command": "just bindings-check",
      "observed": "expected diff: +setAi(current, ai: Ai); +export type Ai = \"off\" | \"on\"; GitLabProject none → { kind: \"none\"; why: NoProject }; +export type NoProject = notRemembered | folderGone{folder} | notOnGitLab{folder}; StoredSettings +ai: Ai"
    },
    {
      "command": "cargo test -p yamt-app --lib in_a_data_folder",
      "observed": "tests::in_a_data_folder::a_launcher_start_opens_the_root_the_last_merge_remembered ... ok"
    }
  ],
  "mutation": {
    "command": "just mutants HEAD (rerun after adding the data-folder test): 105 mutants tested in 17m: 8 missed, 53 caught, 44 unviable",
    "survivors": [
      "src-tauri/src/lib.rs:65 replace == with != in run — wiring: macOS-only line (cfg target_os=macos), not compiled on Linux",
      "src-tauri/src/lib.rs:83 replace log_login_path with () — wiring: macOS-only log of the login PATH, not compiled on Linux",
      "src-tauri/src/login_path.rs:27 take_login_shell_path → Ok(String::new()) / Ok(\"xyzzy\") — wiring: macOS-only; its parts (login_shell_path, parse) are tested on Linux",
      "src-tauri/src/login_path.rs:28 delete ! in take_login_shell_path — wiring: macOS-only SHELL fallback, not compiled on Linux",
      "src-tauri/src/login_path.rs:65 replace < with <= in run_shell — equivalent: deadline boundary at one Instant; poll interval makes both identical",
      "src-tauri/src/graphics.rs:13 replace disable_dmabuf_on_nvidia with () — wiring: start-up call (pre-existing; body only re-routed)",
      "src-tauri/src/start_environment.rs:9 replace set_before_any_thread with () — wiring: setting a process variable in the multi-threaded test binary is the unsound case the function exists to avoid"
    ]
  },
  "acceptance_not_run": [
    "macOS compile of the cfg(target_os=macos) lines (login_path::take_login_shell_path, lib.rs run's login-PATH lines): aarch64-apple-darwin target is installed but `cargo clippy --target aarch64-apple-darwin` fails building objc2-exception-helper (no macOS C compiler/SDK here: cc rejects -arch)",
    "Bundle build (deb/AppImage/app) and a real menu/Dock start (design verify step G): not built here; tauri.conf.json keys were accepted by generate_context at build time"
  ],
  "deviations_from_brief": [
    "Ownership grants from Main: src-tauri/src/merge_requests/{description,discussion_thread,discussions,job_logs,links,list,people,pictures}.rs (Some→Ok readers only), scripts/arch-check.sh, src-tauri/src/graphics.rs, new src-tauri/src/start_environment.rs (the one unsafe block, called by graphics.rs and login_path.rs; UNSAFE_HOME moved).",
    "Docs keeper: project-map and rust-conventions still say the one unsafe is graphics.rs; they should name start_environment.rs (callers graphics.rs, login_path.rs).",
    "IPC4/IPC9: new command set_ai; new/changed types Ai, NoProject, GitLabProject.none.why, StoredSettings.ai; just bindings needed.",
    "RS17: no #[expect] on the YAMT_LAUNCHER/SHELL reads: the workspace configures no disallowed_methods, so the expectation would be unfulfilled (as today's YAMT_AI read had none).",
    "login_path: shell stdout goes to a temp file, not a pipe (a process the start files leave running would hold a pipe open); taken before logging starts per the start_environment precondition, its result logged right after init_tracing.",
    "login_path module compiled as cfg(any(macos, test)) so its shell run is tested on Linux with fake shells; only take_login_shell_path is macOS-only. Test helper retries ETXTBSY (execve(2)).",
    "second_window::range_arguments made pub(crate) so merge_requests/tests.rs can hold show_diff_passes_no_ai_flag; compare::manage_store_in kept (mock_window.rs, read-only, uses it).",
    "Added test tests::in_a_data_folder (lib.rs) to kill the remembered_folder/remember_merge_root mutants; args parse kept under 40 lines via Seen::took_launcher_mark and a counted other_arguments (clippy struct_excessive_bools).",
    "AGENTS.md (src-tauri: line 1 is 32 KB) edited with literal perl substitutions, each asserted to match exactly once."
  ],
  "open_risks": [
    {
      "location": "src-tauri/src/login_path.rs:26 and src-tauri/src/lib.rs:63-69",
      "risk": "macOS-only code never compiled here (no macOS cc for objc2); type errors would surface only on a macOS build"
    },
    {
      "location": "src-tauri/src/login_path.rs:82",
      "risk": "A start file that itself prints __YAMT_PATH_START__ would make the first marker win"
    },
    {
      "location": "src-tauri/yamt.desktop",
      "risk": "Pinned to tauri-cli 2.13.0's default template copied from the binary; a later CLI template change is not detected"
    }
  ]
}
