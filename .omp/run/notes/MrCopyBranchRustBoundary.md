# MrCopyBranchRustBoundary

Agent output (`agent://MrCopyBranchRustBoundary`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-21T08-34-25-773Z_01a297bc-d96d-757b-8965-8fe0f3ad2402/MrCopyBranchRustBoundary.md), collected 2026-12-21T08:43:56.475Z.

{
  "verdict": "pass",
  "checked": [
    "Ownership: all 24 files are in Owned. No src-tauri, frontend or bindings.ts edits (PM4); dependency edges unchanged (PM1).",
    "Contract: `source_branch: String` sits next to `from_fork` with the brief's doc line (CP2), camelCase via serde (row.rs:236). `Node.source_branch` has no default or Option (page.rs:119).",
    "Rule 5, one source of truth: the name comes from the list node (page.rs:237); no extra call. list_query's doc keeps 172/250 and 2026-11-04 and notes sourceBranch was added after (query.rs:72-75).",
    "All 3 MergeRequestRow constructors updated, plus tests/list.rs detailed_rows (the only row-JSON consumer). src-tauri compares no row JSON.",
    "Fixtures: all 15 list pages give each node a bare sourceBranch, forks included. Matches details/REST answers (!12 feature, !13 snooze, mr-conflicts !21-!23, !29). Distinct local-conflicts names: deviation accepted.",
    "RS4 (2 adapters in new test), RS6 (page.rs 351 lines; clippy too-many-lines=40 clean), comments only CP2 doc lines; no plan §2 contradiction (no complexity row)."
  ],
  "findings": [
    {
      "file": "crates/merge-requests/AGENTS.md",
      "line": 1,
      "severity": "should",
      "rule_id": "PM6",
      "problem": "The crate map adds `sourceBranch` to the query's field list but not to `MergeRequestRow`'s field list (`readiness`, `fromFork`, `hasDescription`), though the note says it was updated. The 172/250 sentence and the query/page test lists omit it too. Readers will not find where the copied name comes from, and the map drifts from query.rs.",
      "fix": "Add `sourceBranch` (GitLab's bare source branch name, a fork's included) next to `fromFork` in the row list. Note it was added after the 172/250 measurement. Add the new tests to the query/tests.rs and page/tests.rs lists."
    },
    {
      "file": "tests/glab/README.md",
      "line": 137,
      "severity": "nit",
      "problem": "The new sentence puts !13 and !12 in parentheses but lists !11, !9 and !8 bare, and leaves a short orphan line (`state`, `title`, `sourceBranch`,) mid-paragraph. Nothing gets harder as the app grows.",
      "fix": "Write one list, '!13 `snooze` and !12 `feature` (as their details answers), !11 `reminder-settings`, !9 `archive-finished-boards`, !8 the fork's bare `deploy-previews`', and reflow the paragraph."
    }
  ]
}
