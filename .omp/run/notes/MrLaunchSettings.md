# MrLaunchSettings

Agent output (`agent://MrLaunchSettings`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-08T10-48-16-838Z_01a25544-b8c6-745e-8a78-20f31eda65ef/MrLaunchSettings.md), collected 2026-12-08T11:26:42.565Z.

{
  "summary": "yamt-settings now has the AI switch: `Ai` off (default)/on, `StoredSettings.ai` (file and IPC key `ai`, written only when `on`, any other value `Broken`) and `set_ai`. The new `last_project.rs` adds `remember_project` (the root plus a newline, written through `write_text`) and `last_project` (`None` when the file is missing, one trailing LF/CRLF trimmed, an empty or relative line `Broken`, an unreadable file `ReadFailed`). The tests are in `tests/ai.rs` and `tests/last_project.rs`, and AGENTS.md is updated.",
  "files_changed": [
    "crates/settings/src/lib.rs",
    "crates/settings/src/file.rs",
    "crates/settings/src/last_project.rs",
    "crates/settings/tests/ai.rs",
    "crates/settings/tests/last_project.rs",
    "crates/settings/tests/config/mod.rs",
    "crates/settings/tests/antialiasing.rs",
    "crates/settings/tests/settings.rs",
    "crates/settings/AGENTS.md"
  ],
  "tests_added": [
    {
      "name": "ai::a_file_without_ai_reads_as_off_and_off_is_not_written",
      "proves": "A missing key reads as Off and leaves the file byte-identical. set_ai(On) then set_ai(Off) leaves no `ai` key."
    },
    {
      "name": "ai::ai_on_is_written_and_read_back",
      "proves": "The file text is exactly the pretty JSON with \"ai\": \"on\". read and stored_at_start both give On."
    },
    {
      "name": "ai::an_unknown_ai_value_is_broken_and_nothing_is_written",
      "proves": "\"ai\": \"yes\" is Broken with a message starting \"`ai`: \". set_ai and set_theme fail and the file is unchanged."
    },
    {
      "name": "ai::ai_crosses_the_ipc_spelled_as_in_the_file",
      "proves": "serde of Ai and of StoredSettings.ai gives off/on and reads back. name() equals the serde spelling."
    },
    {
      "name": "ai::unknown_entries_are_kept",
      "proves": "A set_ai change keeps foreign entries such as `window`."
    },
    {
      "name": "last_project::nothing_is_remembered_before_the_first_window",
      "proves": "No file gives Ok(None)."
    },
    {
      "name": "last_project::the_last_root_written_is_the_one_read",
      "proves": "After two writes the second root is read back, and the file text is the root plus a newline."
    },
    {
      "name": "last_project::remembering_creates_the_folder",
      "proves": "A missing data folder is created, and it holds only `last-project` (no tmp file left behind)."
    },
    {
      "name": "last_project::a_relative_or_empty_line_is_broken",
      "proves": "A relative line, a lone \"\\n\" and an empty file are each Error::Broken."
    },
    {
      "name": "last_project::a_crlf_line_reads_as_its_root",
      "proves": "\"/work/project\\r\\n\" reads as \"/work/project\"."
    },
    {
      "name": "last_project::an_unreadable_file_is_read_failed",
      "proves": "A directory at the file's path gives Error::ReadFailed."
    }
  ],
  "smoke_evidence": [
    {
      "command": "cargo test -p yamt-settings",
      "observed": "Running tests/ai.rs … test result: ok. 5 passed; 0 failed. Running tests/last_project.rs … test result: ok. 6 passed; 0 failed. All other binaries ok: lib 5, agent 6, antialiasing 5, discussion_details 4, language_servers 10, relocate 10, settings 18, themes 3."
    },
    {
      "command": "ai_on_is_written_and_read_back: file text it asserts (passed)",
      "observed": "\"{\\n  \\\"ai\\\": \\\"on\\\",\\n  \\\"antialiasing\\\": \\\"subpixel\\\",\\n  \\\"theme\\\": \\\"dark\\\"\\n}\\n\""
    },
    {
      "command": "cargo clippy -p yamt-settings --all-targets -- -D warnings",
      "observed": "Checking yamt-settings v0.7.7 … Finished `dev` profile; no warnings"
    },
    {
      "command": "cargo fmt -p yamt-settings --check",
      "observed": "no output (clean)"
    },
    {
      "command": "just arch-check",
      "observed": "arch-check: ok"
    }
  ],
  "mutation": {
    "command": "just mutants HEAD → Found 14 mutants to test; 14 mutants tested in 17s: 12 caught, 2 unviable",
    "survivors": []
  },
  "acceptance_not_run": [],
  "deviations_from_brief": [
    "Added a field to the StoredSettings literals in tests/config/mod.rs, tests/antialiasing.rs and tests/settings.rs (`ai: Ai::Off`), which the new field requires. All are inside Owned.",
    "Added an extra test, last_project::an_unreadable_file_is_read_failed, which pins the ReadFailed branch named in the contract doc.",
    "Broken message for a bad last-project line: \"`<line>` is not an absolute path\" (not specified by the brief). Error::NotAbsolute is not used, because the contract names Broken."
  ],
  "open_risks": [
    {
      "location": "src-tauri / frontend/src/ipc/bindings.ts",
      "risk": "StoredSettings gains `ai`, so the generated bindings now differ until the orchestrator regenerates them; `just bindings-check` fails until then. A grep found no StoredSettings literal in src-tauri, but yamt-app was not compiled."
    }
  ]
}
