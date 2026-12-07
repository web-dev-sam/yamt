# BoundaryReviewMrListFixesR1

Agent output (`agent://BoundaryReviewMrListFixesR1`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-07T11-28-34-760Z_01a25043-41c8-70d7-9791-3f127c29f649/BoundaryReviewMrListFixesR1.md), collected 2026-12-07T11:57:14.839Z.

{
  "verdict": "pass",
  "checked": [
    "#2631 fixed: mergeRequestsPages.ts keeps only openings, pageProblem and the open calls, with toasts narrowed to Pick<Toasts,\"show\">. createState builds toasts and rowActions through repliesOf (mergeRequests.ts:175).",
    "#2632 fixed: shownOf's clearAll comes out as clearFilters (mergeRequests.ts:265), so the slice has one clearAll from searchOf (:281). The type is Omit<Shown,\"clearAll\"> & ListSearch; createPersonView never read clearAll.",
    "PM10: mergeRequestsSearch.ts imports only vue and ../mergeRequests. The new edges match the slice pattern, and mergeRequestsPages.ts imports only claimRow/setRow from actions, so there is no cycle.",
    "Accepted deviation: FilterActions.clearAll is now a readonly property (mergeRequestFilters.ts:41), the granted line. Its callers (filters test :277, MergeRequestsView.vue:248 via the slice) are unaffected.",
    "search has 3 writers (setSearch, searchOf clearAll, show). Clear filters is tested at slice level (mergeRequests.test.ts:1600, :1624) and in mergeRequestsSearch.test.ts. mergeRequests.ts is 299 lines (open risk accepted).",
    "Accepted for the docs keeper (#2633): tree.md/state.md lack mergeRequestsSearch.ts and the toasts/rowActions owner, and state.md:78 still says the search is kept across Clear filters."
  ],
  "findings": [
    {
      "file": "frontend/src/ui/AGENTS.md",
      "line": 89,
      "severity": "should",
      "problem": "The fix's own guide text says createState builds the toasts next to the row actions through `rowActionsOf`, but no such function exists; the helper is `repliesOf` (mergeRequests.ts:175). The answer to #2631's question 'where do row actions come from?' now points a reader to a name that grep cannot find.",
      "fix": "Replace `rowActionsOf` with `repliesOf` in AGENTS.md:89."
    }
  ]
}
