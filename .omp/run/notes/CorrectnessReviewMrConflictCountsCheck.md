# CorrectnessReviewMrConflictCountsCheck

Agent output (`agent://CorrectnessReviewMrConflictCountsCheck`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-07T11-28-34-760Z_01a25043-41c8-70d7-9791-3f127c29f649/CorrectnessReviewMrConflictCountsCheck.md), collected 2026-12-07T13:07:14.089Z.

{
  "verdict": "pass",
  "checked": [
    "Orientation traced: merge_tree(target, source), so stage 2 = target; sides give local = source as in Resolve. Missing side = base and the not-text rule match session open.rs; both use Options::default() (merge_data.rs:83).",
    "!40 hand-checked: title LocalOnly (1,1), return conflict 2, f1..f7 add/add 7×2=14, logo.bin binary: (1,1,16), 9 paths, 4 more, 1 not text. Unit sums (2,1,2), (3,2,0), (0,0,14) match.",
    "Sweep (uncounted_rows): decided rows excluded, recorded reason beats the stop, only GitLab conflicts sent. Every sent row reaches to_check, so none stays `checking`. kept cannot underflow.",
    "Tests fail without the feature: past deadline → TooSlow; contacted marker; stages = ls-files -u both ways; RK80 (local_merge::start + MergeSession, !40/!42); readiness tables; merge_phase.",
    "Survivors accepted as VF7(a): conflict_count.rs:142 (> vs >=) and merges.rs:99 (< vs <=) differ only on an exact Instant tie. Deviations accepted: merges.rs split, !11 commitsUnknown, version() → gitFailed.",
    "merge-tree -z output matches git v2.38 real_merge. RK52: new reads are cat-file only, with GIT_NO_LAZY_FETCH. No tests were run."
  ],
  "findings": [
    {
      "file": "crates/merge-requests/src/check.rs",
      "line": 157,
      "severity": "should",
      "problem": "Three stop reasons are recorded only at their stop sites and no test drives them: NoRemote (157), GitFailed for `version()` (151) and for `missing_commits` (309). A wrong variant at any of them passes every test; nothing else builds on it.",
      "fix": "Add a local_conflicts.rs test that runs `git remote remove origin` in `load_with`'s `between` and expects 40, 41, 44 as `noRemote` and 49 as `commitsUnknown`.",
      "rule_id": "VF7"
    },
    {
      "file": "crates/merge-requests/src/conflict_count.rs",
      "line": 87,
      "severity": "should",
      "problem": "`conflicted_files` groups stages with a linear `find` per stage: quadratic in conflicted paths, run before the first deadline check, so tens of thousands of paths cost seconds beyond MERGE_TIMEOUT. Nothing grows harder.",
      "fix": "Group runs of equal paths, since git sorts stages by path, or index each path's slot with a `HashMap<&Path, usize>`."
    },
    {
      "file": "crates/merge-requests/src/conflict_count/tests.rs",
      "line": 141,
      "severity": "nit",
      "problem": "`line_counts` is symmetric in local/remote (count.rs:24-26), so this test still passes with source and target swapped; its name claims an orientation check it cannot make. Nothing gets harder.",
      "fix": "Rename it to what it pins, e.g. `a_one_sided_change_beside_a_conflict_counts_its_lines`."
    }
  ]
}
