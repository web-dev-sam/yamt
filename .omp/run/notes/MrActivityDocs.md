# MrActivityDocs

Agent output (`agent://MrActivityDocs`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-31T21-12-25-171Z_01a2cdf2-6753-73bc-b30e-c504e70edacf/MrActivityDocs.md), collected 2027-01-01T00:19:35.112Z.

{
  "summary": "Docs now describe #212 (person activity dot) as built at cf7f1750: read_activity command (ipc-contract, src-tauri/AGENTS: offer users, 21 commands, open_page pages, tests/activity.rs), crate activity/ modules, activityDomain/fixture, core internal/activity.ts, window state/queue/menu/dot (architecture §3.5/§3.9/§4/§5.1/§5.4, tree.md, state.md), plan row 212, RK84–RK86 and RK58 via contractFindings, CHANGELOG Added entry, map Verified line cf7f1750.",
  "files_changed": [
    "docs/architecture.md",
    ".omp/skills/project-map/SKILL.md",
    ".omp/skills/project-map/tree.md",
    ".omp/skills/project-map/state.md",
    ".omp/skills/ipc-contract/SKILL.md",
    ".omp/skills/risk-register/SKILL.md",
    "docs/plan.md",
    "CHANGELOG.md",
    "src-tauri/AGENTS.md",
    "crates/merge-requests/AGENTS.md",
    "frontend/src/ipc/AGENTS.md",
    "frontend/src/mergeRequests/AGENTS.md",
    "frontend/src/ui/AGENTS.md"
  ],
  "map_check": "map-check: ok",
  "left_stale": [
    "src-tauri/src/merge_requests.rs is 436 lines, over RS6's 400-line file limit; split a module out (e.g. the offer helpers).",
    "frontend/src/ui/mergeRequests.ts is 299 of 300 lines; the next addition needs a split.",
    "docs/slices/briefs/mr-activity-verify.md step C says '1 week shows no dot', but under the 2027-01-01 fixture clock !110 shows one; fix the expectation.",
    "scripts/map-check.sh scans only src-tauri/src/*.rs for commands, so read_activity in merge_requests/activity.rs (and other subdirectory commands) is not checked; scan subdirectories too.",
    "tests/glab/README.md:45 table cell padding is misaligned after the mr-activity row; re-pad it."
  ]
}
