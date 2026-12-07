# BoundaryReviewMrListFixes

Agent output (`agent://BoundaryReviewMrListFixes`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-07T11-28-34-760Z_01a25043-41c8-70d7-9791-3f127c29f649/BoundaryReviewMrListFixes.md), collected 2026-12-07T11:50:41.051Z.

{
  "verdict": "fail",
  "checked": [
    "Ownership: all 11 touched files are in the brief's Owned list; none outside it.",
    "PM10/PM5: new files import no window root, lsp/ or internal/. The replied callback avoids a real RowReply type cycle (mergeRequestRowReplyText imports type RowReply from mergeRequestActions).",
    "Vision 2: only createToasts' show/dismiss write toasts; the slice exposes toasts + dismissToast. Writers: replied (pageState), openChanges. Words unchanged; no new logs.",
    "Part A: searchOf.clearAll empties the search after shown.clearAll; clearable = isFiltered or search text; only the View calls clearAll. Contract test flipped (mergeRequests.test.ts:1600).",
    "Clean cutover: both row status lines and their computeds removed; one-variant Opening/RowActing kept for claimRow (accepted). RowActing import in the test still used (:1137).",
    "MergeRequestToasts.vue: VU5/VU6/VU18 fine; theme tokens exist; z-30 above the description's z-20. Accepted: VU15 reason, drop-and-append replace, title from rows."
  ],
  "findings": [
    {
      "file": "frontend/src/ui/mergeRequestsPages.ts",
      "line": 34,
      "severity": "block",
      "rule_id": "principles §2",
      "problem": "`pageState` makes the page-opening module also build the Resolve/Continue row actions (`createRowActions`) and the toast store, and map replies to words. The slice's `rowActions` and `toasts` now appear only inside `...pageState(...)` in a file named for pages, so 'where do row actions come from?' no longer has a 30-second answer: a second job.",
      "fix": "Leave mergeRequestsPages.ts with openings, pageProblem and openChanges(+toasts.show). Build `toasts` and `rowActions` (with the replied→rowReplyText mapper) in createState. If the 300-line cap binds, move a self-contained part such as searchOf/dueDatesOf out of mergeRequests.ts."
    },
    {
      "file": "frontend/src/ui/mergeRequests.ts",
      "line": 276,
      "severity": "should",
      "problem": "The returned slice has two `clearAll`s: `...shown` (filters only) at :274 and `...searchOf` at :276. Part A holds only by spread order, so reordering the spreads would silently bring back the old rule; a reader has to know the later spread overrides the earlier.",
      "fix": "Take Shown's clearAll out before spreading (`const { clearAll: clearFilters, ...rest } = shown`) and pass `clearFilters` to searchOf, so the slice has a single `clearAll`."
    },
    {
      "file": ".omp/skills/project-map/tree.md",
      "line": 306,
      "severity": "should",
      "rule_id": "PM6",
      "problem": "No map file names mergeRequestToasts.ts or MergeRequestToasts.vue, so `just map-check` fails on the committed tree. The notes' 'map-check: ok' must have run while the files were untracked (git ls-files). tree.md:306 still says `Opening` fetching | refused, and state.md and architecture §5.1 have no `toasts` owner row.",
      "fix": "Docs keeper: add tree.md rows for both files and pageState, change Opening to fetching only, and add the `toasts` owner and writer row (createToasts; show via replied/openChanges) to state.md and architecture §5.1."
    }
  ]
}
