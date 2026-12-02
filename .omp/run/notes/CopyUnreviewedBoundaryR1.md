# CopyUnreviewedBoundaryR1

Agent output (`agent://CopyUnreviewedBoundaryR1`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-02T21-01-30-430Z_01a2388f-fdbe-7633-94b9-2bd42c5fae5e/CopyUnreviewedBoundaryR1.md), collected 2026-12-02T21:17:01.766Z.

{
  "verdict": "pass",
  "checked": [
    "#2616 fixed: the rule's one definition is the exported isReviewed at rangeReviewed.ts:53. Grep of frontend/src for ===/!== \"reviewed\" and isLeftToReview finds only that line.",
    "Every caller uses it: rangeFolderSums.ts:40,60,78, RangeView.vue:80, and rangeReviewed.ts:102,125,134. Other mark readers use a different rule (viewKind tests changedSinceReview).",
    "Edges rangeFolderSums→rangeReviewed and RangeView→rangeReviewed stay inside the range root (PM9). rangeReviewed imports neither, so no cycle. The predicate sits with the marks owner (state.md row 67).",
    "reviewedFolders is unchanged in behaviour: the done and not-done branches swapped places with the same effects. leftToReview and unreviewedPaths negate isReviewed where isLeftToReview was.",
    "RangeView local computed renamed fileReviewed (no shadowing); both uses updated: reviewedLook and :aria-pressed.",
    "Docs: AGENTS.md:17 updated; tree/state/architecture never named isLeftToReview. Deviations accepted (no cycle, rename, docs line, no new tests with 0 mutation survivors)."
  ],
  "findings": []
}
