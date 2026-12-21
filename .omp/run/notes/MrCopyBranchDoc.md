# MrCopyBranchDoc

Agent output (`agent://MrCopyBranchDoc`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-21T08-34-25-773Z_01a297bc-d96d-757b-8965-8fe0f3ad2402/MrCopyBranchDoc.md), collected 2026-12-21T09:09:23.044Z.

{
  "summary": "Docs updated for the source-branch copy; `just map-check` passes. architecture.md: the list query gains `sourceBranch` (172 measured before it), plus `MergeRequestRow.sourceBranch`, its TS type, `MergeRequestBranchCopy.vue` and the row controls. tree.md and ipc-contract have the new field and files; the map is verified against `a8b61755`. Plan §2 has row #211; CHANGELOG has one Added line. state.md unchanged: the copy outcome is the component's own state.",
  "files_changed": [
    "docs/architecture.md",
    "docs/plan.md",
    "CHANGELOG.md",
    ".omp/skills/project-map/tree.md",
    ".omp/skills/project-map/SKILL.md",
    ".omp/skills/ipc-contract/SKILL.md"
  ],
  "map_check": "map-check: ok",
  "left_stale": [
    "crates/merge-requests/AGENTS.md:1 — its description of tests/list.rs does not mention the copy-branch rows added in 3881d4cc (open risk in MrCopyBranchRustR1 notes); add them",
    "docs/slices/SLICES.md shows an uncommitted working-tree change that this slice did not make; it is someone else's"
  ]
}
