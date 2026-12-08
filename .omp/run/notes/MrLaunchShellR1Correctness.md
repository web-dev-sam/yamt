# MrLaunchShellR1Correctness

Agent output (`agent://MrLaunchShellR1Correctness`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-08T10-48-16-838Z_01a25544-b8c6-745e-8a78-20f31eda65ef/MrLaunchShellR1Correctness.md), collected 2026-12-08T12:40:51.700Z.

{
  "verdict": "pass",
  "checked": [
    "#2676 fixed: start_range and start_merge go through spawn → second_yamt, which calls env_remove(LAUNCHER_VAR) (:44). Nothing else starts current_exe. The new test checks get_envs shows (YAMT_LAUNCHER, None).",
    "#2677 fixed: tasks.json now runs `yamt --diff` and its detail credits the Settings AI switch. No other --ai in .vscode/, scripts/ or justfile; README, CHANGELOG and docs are the docs keeper's.",
    "#2678 fixed: asks_login_shell (exhaustive match) and login_shell carry the decisions. Their tests catch an inverted guard and a dropped empty-SHELL filter. The fake shell runs eval \"$4\", so the marker-built printf is tested.",
    "Survivors login_path.rs:34 (→Ok(\"\"), →Ok(\"xyzzy\")) accepted as VF7 (c) wiring: shell → path? → set → Ok, with no guard or branch. Caveat: (c) asks for a smoke and macOS was not smoked; the brief's smoke is Linux-only.",
    "#2679 fixed: the relative-folder test compares not_on_gitlab(\"rel\") with current_dir().join(\"rel\"), so it fails if std::path::absolute is removed. No src-tauri test calls set_current_dir.",
    "Accepted deviation: show_diff_passes_no_ai_flag became a no-`--ai` assert in second_window's range-argument test; parsing back to Range would also reject --ai. No tests run by me."
  ],
  "findings": []
}
