# MrCopyBranchRustCorrectness

Agent output (`agent://MrCopyBranchRustCorrectness`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-21T08-34-25-773Z_01a297bc-d96d-757b-8965-8fe0f3ad2402/MrCopyBranchRustCorrectness.md), collected 2026-12-21T08:43:40.415Z.

{
  "verdict": "pass",
  "checked": [
    "Contract met: row field next to from_fork with the brief's doc; Node.source_branch has no default or Option; row copies it unchanged (page.rs:237); the query asks it before targetBranch; both other row builders updated.",
    "Tests would fail without the feature: the source-branch test covers fork !8 and differs from target `main`; the missing-field test fails under Option or default; snooze_a_reminder pins `snooze`; tests/list.rs checks `sourceBranch`.",
    "All 16 graphql-page-*.json have a sourceBranch per node (jq; no symlinks or after-post variants); unique per page; match details answers (merge-requests !12 !13, mr-conflicts !21 !22 !23 !29) and local_conflicts.rs pairs.",
    "Accepted: local-conflicts deviation (no details/branches answers there; GitLab allows one open MR per source/target pair) and the frontend typecheck risk (web slice follows). No risk-register row touched (RK52/RK80 use target_branch).",
    "query.rs doc keeps 172/250 of 2026-11-04 and says sourceBranch came after it. Mutation: 3 mutants, 2 caught, 1 unviable, no survivors kept, so no VF7 check needed. I ran no tests."
  ],
  "findings": [
    {
      "file": "crates/merge-requests/AGENTS.md",
      "line": 1,
      "severity": "should",
      "rule_id": "R-open-1",
      "problem": "The AGENTS.md copy of the list query's field list now includes `sourceBranch` and is still followed by \"172 of 250 logged in on gitlab.com on 2026-11-04\". It claims a measurement of a query that was never measured and contradicts query.rs's doc. As the query grows, a reader cannot tell which complexity figure is real.",
      "fix": "After the 172-of-250 clause, add \"measured before `sourceBranch` was added\" (the words query.rs uses), or point to list_query's doc instead of restating the number."
    },
    {
      "file": "tests/glab/README.md",
      "line": 173,
      "severity": "should",
      "problem": "The local-conflicts entry still names !41, !46 and !48 by `feature/clean`, !43 by `feature/merged`, and !42, !44 and !47 by `feature/due-dates`. Their list nodes now send other `sourceBranch` names (e.g. !41 `feature/card-labels`). A later copy-button test or recipe written from this README would expect the wrong name.",
      "fix": "Add one sentence to the local-conflicts entry: the branch names there are the commits each `diffHeadSha` is at, and each node's `sourceBranch` is its own distinct name (list them or say \"see the page\")."
    },
    {
      "file": "tests/glab/README.md",
      "line": 140,
      "severity": "nit",
      "problem": "The paragraph was left unreflowed: `state`, `title`, `sourceBranch`, sits alone on a short line. Nothing gets harder.",
      "fix": "Reflow the merge-requests paragraph to the file's 120-column width."
    }
  ]
}
