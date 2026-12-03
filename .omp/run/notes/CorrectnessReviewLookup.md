# CorrectnessReviewLookup

Agent output (`agent://CorrectnessReviewLookup`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-02T21-01-30-430Z_01a2388f-fdbe-7633-94b9-2bd42c5fae5e/CorrectnessReviewLookup.md), collected 2026-12-03T09:32:01.397Z.

{
  "verdict": "pass",
  "checked": [
    "Contract met (open.rs:69-105): merge_request_changes has prepare_open's old steps and no range_dir, so no PairLock. prepare_open = changes, require_not_shown, to_open; answers unchanged. Re-export at lib.rs:65.",
    "CLI fit: resolved.list() moves resolved out while to_open.project stays usable (partial move). unwrap needs only OpenReply: Debug. No-Debug open risk accepted: CLI maps errors via refusal_line.",
    "Tests read, not run. Lock test: a lock taken in merge_request_changes fails unwrap; prepare_open AlreadyOpen shows the lock still held. List test: another spec changes the entries. Fetch test pins RK40.",
    "RK30/RK40: the lock-free path only resolves and fetches (fetch_without_refs, no ref moved). The 16 existing open.rs tests are unchanged and cover the shared refusals through merge_request_changes.",
    "Mutants: `just mutants HEAD` made 2, both unviable Ok(Default) bodies (open.rs:74, :103); no survivors kept, nothing for VF7. Commit touches only Owned files and .omp/run artifacts.",
    "Deviation accepted: the AGENTS.md paragraph is appended, like the #195/#199 ones; the existing prepare_open entry is still accurate."
  ],
  "findings": [
    {
      "file": ".omp/skills/risk-register/SKILL.md",
      "line": 54,
      "severity": "nit",
      "rule_id": "RK40",
      "problem": "RK40's owner column still names only `prepare_open`, but the fetch now lives in `merge_request_changes`, which the CLI calls without `prepare_open`. A reader looking for RK40's guard would miss that entry point.",
      "fix": "Docs keeper: name `merge_request_changes` (fetch_unless_local) in RK40's owner column next to `prepare_open`."
    }
  ]
}
