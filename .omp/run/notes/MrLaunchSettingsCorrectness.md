# MrLaunchSettingsCorrectness

Agent output (`agent://MrLaunchSettingsCorrectness`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-08T10-48-16-838Z_01a25544-b8c6-745e-8a78-20f31eda65ef/MrLaunchSettingsCorrectness.md), collected 2026-12-08T11:28:13.474Z.

{
  "verdict": "pass",
  "checked": [
    "`ai` key read via `entry`, written only when On. ai.rs:14 fails on always-write (Off leaves no key); ai.rs:35 pins the exact file text plus read and stored_at_start; ai.rs:52: \"yes\" is Broken, nothing written.",
    "Ai serde lowercase equals name(), for Ai and StoredSettings.ai (ai.rs:76). set_ai goes through change, foreign entries kept (ai.rs:98). No serde(default) added. No StoredSettings literal outside the crate (grep).",
    "last_project.rs traced: NotFound gives None, other io errors ReadFailed (:79); one \\n then one \\r stripped, so a \\n-only strip fails the CRLF test. Relative, \"\\n\" and \"\" are Broken; write creates the folder, no tmp left.",
    "RK82/RK83 (design §3.2): this slice's tests exist (last root read, relative/empty Broken, a missing ai key reads Off). A torn file can't happen: write_text renames atomically.",
    "Mutants: survivors.txt shows `just mutants HEAD`, 14 mutants: 12 caught, 2 unviable, none kept, so no VF7 check. lib.rs, file.rs and last_project.rs are covered. I ran no tests (no block needs one).",
    "Deviations accepted: ai: Ai::Off in test literals (needed); extra ReadFailed test; Broken, not NotAbsolute (the contract names Broken). The stale-bindings risk is accepted per the context."
  ],
  "findings": []
}
