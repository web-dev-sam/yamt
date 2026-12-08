# MrReviewStartPickWebCorrectness

Agent output (`agent://MrReviewStartPickWebCorrectness`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-08T17-43-28-041Z_01a256c0-d629-738a-9f64-088ff15ad3b1/MrReviewStartPickWebCorrectness.md), collected 2026-12-08T18:07:01.179Z.

{
  "verdict": "pass",
  "checked": [
    "waiting (ReviewMode.vue:64) is sorted && loading>0; loading is core reviewOrdered's count over the shown rows (mergeRequestsShown.ts:131-140), the same count the words use.",
    "Failed order: waiting false, so v-else icon keeps text-problem-error; the failed-colour test fails if the spinner replaced it. aria-busy false/true/false, as in MergeRequestPersonMenu.vue:49-54.",
    "Test :286 fails with the feature deleted, if review mode always spins (late, loading 0), or if it ignores the sort (off, filters set). Its pre-change failure is in the note.",
    "Mutation: no .ts changed and VF7 skips .vue, so no run is correct. Part 2 is the owner decision (SLICES.md:13-16). ui/AGENTS.md:85 still names only the person icon; left to the docs keeper.",
    "Open risk, no path found: tooltip `updated` re-shows a shown tip with new text; under full every row with openDiscussions>0 is loading on each page, after a refresh and after a start mode switch.",
    "Also ruled out: rows with openDiscussions 0 are never asked (CheckedRow is readiness only); due dates are sync; withReview does not toggle; the z-10 menu cannot cover the z-500 tip; reloads are user-started."
  ],
  "findings": [
    {
      "file": "frontend/src/ui/MergeRequestsPage.test.ts",
      "line": 286,
      "severity": "should",
      "problem": "The test checks only loading = N (≥2 in the fixture [INFERENCE]) and loading = 0. Writing the predicate as `loading > 1` would pass and stop the spinner while the last row still loads. Nothing else depends on this rule, so it does not get harder to change as the app grows.",
      "fix": "Add a check at loading exactly 1: advance the fixture's timers until reviewSort.loading === 1, then assert aria-busy=\"true\" and animate-spin."
    }
  ]
}
