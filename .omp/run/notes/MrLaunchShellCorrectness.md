# MrLaunchShellCorrectness

Agent output (`agent://MrLaunchShellCorrectness`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-08T10-48-16-838Z_01a25544-b8c6-745e-8a78-20f31eda65ef/MrLaunchShellCorrectness.md), collected 2026-12-08T12:26:37.545Z.

{
  "verdict": "fail",
  "checked": [
    "Start rule (args.rs took_launcher_mark/invocation): -psn_ skipped anywhere but kept as --repo's value; --last-project alone or Launcher with no args → LastProject; Command → Merge{.}; help/version still win; tests fail if it is deleted",
    "Last project: written by merge (absolute show-toplevel root), manage_range_in, manage_compare_in (found only); launcher_folder covers nothing/broken/gone/ok; non-UTF-8 test catches a lossy write; lib child test uses XDG_DATA_HOME",
    "Login PATH: markers with no newline; first start marker, then end, empty value rejected; stdout to temp file, stdin null, stderr dropped; try_wait poll, kill+wait at 5 s; set_var before init_tracing, no thread yet",
    "No --ai/YAMT_AI left in Rust: --ai is an unknown argument (args tests, cli.rs); range_arguments has 7 entries and no --ai; every state.gitlab reader maps Err(_) to the old NO_PROJECT reply; AI read once in open_with_data_folder (RK83)",
    "Survivors: login_path.rs:65 `<`→`<=` accepted as (a), only one 20 ms poll apart; graphics.rs:13 and start_environment.rs:9 accepted: they hold no decision, and a test would break the SAFETY rule that no other thread exists",
    "Bundle: yamt.desktop matches tauri-cli's default with --last-project and no MimeType; Info.plist has LSEnvironment YAMT_LAUNCHER=1 + PATH; tests read tauri.conf.json keys. No tests run by me"
  ],
  "findings": [
    {
      "file": "src-tauri/src/second_window.rs",
      "line": 27,
      "severity": "block",
      "rule_id": "RK81",
      "problem": "spawn() passes YAMT_LAUNCHER=1 on to every second yamt (Show Diff, Resolve's merge window). On macOS each one then counts as StartedBy::Launcher and runs `<shell> -i -l -c` again before opening, up to 5 s each. That breaks the brief's 'command starts are untouched', StartedBy's doc ('a second window — is a command') and design §2's 'an inherited variable changes nothing'.",
      "fix": "Remove LAUNCHER_VAR (made pub(crate)) from the child's environment in spawn with `command.env_remove(LAUNCHER_VAR)`. Build the Command in a helper and add a test that checks get_envs() shows YAMT_LAUNCHER removed."
    },
    {
      "file": ".vscode/tasks.json",
      "line": 169,
      "severity": "block",
      "problem": "The GitLab playground task still runs `target/debug/yamt --diff --ai`. That start now exits 2 with 'unknown argument --ai', so the owner's button opens no window. Its detail text (line 167) also still promises --ai. No slice of this feature owns the file: MrLaunchWeb owns only app-session.",
      "fix": "Route a grant to remove `--ai` from the command and the detail, and say the AI comes from the Settings switch."
    },
    {
      "file": "src-tauri/src/lib.rs",
      "line": 66,
      "severity": "should",
      "rule_id": "VF7",
      "problem": "Survivors lib.rs:65, lib.rs:83, login_path.rs:27/28 are kept as 'macOS-only, not compiled on Linux', which is not VF7 (a), (b) or (c). No test kills them, macOS CI included, so the Launcher-only guard and the SHELL fallback go untested. An inverted guard runs the shell on every terminal start and never on a Dock start.",
      "fix": "Move the guard and the shell choice into pure functions compiled under cfg(any(macos, test)) and unit-test them on Linux, e.g. `asks_login_shell(StartedBy) -> bool` and `login_shell(Option<OsString>) -> OsString`."
    },
    {
      "file": "src-tauri/src/merge_requests.rs",
      "line": 103,
      "severity": "should",
      "problem": "a_folder_without_a_gitlab_remote_answers_why passes in an already-absolute TempDir, so the test still passes if std::path::absolute is removed. Yet `yamt --diff` hands in \".\", and the MrLaunchWeb window that renders `folder` would then show \".\". Nothing tests the brief's '<absolute>' line.",
      "fix": "Add a unit test that `not_on_gitlab(Path::new(\"rel\"))` equals NotOnGitLab with folder = current_dir().join(\"rel\") as lossy text."
    }
  ]
}
