# CorrectnessReviewMrConflictCountsCheckR1

Agent output (`agent://CorrectnessReviewMrConflictCountsCheckR1`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-07T11-28-34-760Z_01a25043-41c8-70d7-9791-3f127c29f649/CorrectnessReviewMrConflictCountsCheckR1.md), collected 2026-12-07T13:14:06.466Z.

{
  "verdict": "fail",
  "checked": [
    "#2638 fixed: CheckedRow type doc and readiness doc (row.rs:140,146) now cover rows sent without a local merge; bindings.ts changes only those two lines.",
    "#2639 fixed: merge-core LineCounts::saturating_add is the one sum, used by line_counts and conflict_count lines_read; old add deleted; still saturates.",
    "#2641 NoRemote (check.rs:157) covered: test checks exact stopped_rows(NoRemote) and exact problem. Accepted: set-url before load, since remotes are read before between.",
    "#2641 missing_commits GitFailed (check.rs:309) covered: exact rows (!44 headMoved, as paired_rows records it before the stop) and counts (0,0,1).",
    "Mutation: none kept (2 caught, 1 unviable; covers count.rs, conflict_count.rs), so no VF7 reason to check. Ran no tests; the block comes from reading run.rs spawn code."
  ],
  "findings": [
    {
      "file": "crates/merge-requests/src/check.rs",
      "line": 151,
      "severity": "block",
      "rule_id": "VF7",
      "problem": "#2641 is only partly fixed: version()'s GitFailed stop is still untested, and the notes' reason (needs a fake git or a changed Repo) is wrong. Commands spawn with current_dir(root), version() is the first git run, and a missing folder makes the spawn fail, which maps to GitFailed.",
      "fix": "Add a local_conflicts.rs test whose load_with `between` renames setup.root() away, as move_bare_away does. Expect stopped_rows(GitFailed), (merges, kept) = (0, 10) and Some problem."
    }
  ]
}
