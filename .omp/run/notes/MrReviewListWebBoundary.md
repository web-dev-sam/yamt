# MrReviewListWebBoundary

Agent output (`agent://MrReviewListWebBoundary`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-08T10-48-16-838Z_01a25544-b8c6-745e-8a78-20f31eda65ef/MrReviewListWebBoundary.md), collected 2026-12-08T11:16:22.774Z.

{
  "verdict": "pass",
  "checked": [
    "Ownership: all changed files are Owned or the 4 granted tests; person view, mergeRequestsShown.ts, reviewOrder.ts untouched; no script/justfile smoke relies on the old Reviewer+Ready preset.",
    "A: withReview = {...filters, review: who} (filters.ts:189), same spread-and-set as withDraft/cleared; one writer filterActions.review over gated filters.value (mergeRequestFilters.ts:94); `reviewing` gone from code.",
    "B: ReviewSort.vue deleted, its switch moved into one `text` computed (ReviewMode.vue:42) for v-tooltip+aria-label; menu label stays REVIEW_MODE; error colour only when failed; border from sort !== null.",
    "E: Discussions span/button (ref, aria-pressed, disabled, discussionsPressed) right after <h2>, before ml-auto (MergeRequestsView.vue:179); listShownAgain still focuses discussionsButton; nothing else moved.",
    "PM10 holds: ReviewMode.vue imports ../mergeRequests index, mergeRequestsShown type, mergeRequestsText, tooltip only; navigator.platform matches ui/ pattern; VU2/VU5/VU6 fine. Open risk at :75 judged not block.",
    "Both AGENTS.md (ui:61, ui:83, mergeRequests:25) describe the new rule, props and header order; stale tree.md/state.md:78/architecture rows are the docs keeper's."
  ],
  "findings": [
    {
      "file": "frontend/src/ui/MergeRequestReviewMode.vue",
      "line": 75,
      "severity": "should",
      "problem": "Not a block. The long sorted/failed tip has no room above the filter row, so it drops below and covers the first items of the menu opened by the same hover. This follows from the owner's ask (B2) on a hover-opened button. It vanishes on pointerleave as the pointer heads into the menu, so nothing is lost; nothing gets harder as the app grows.",
      "fix": "Ask the owner (product question, DR6): keep it, or show the order's words as the menu's first line or keep the tip above the button while its menu is open."
    },
    {
      "file": "frontend/src/ui/mergeRequestsText.ts",
      "line": 105,
      "severity": "should",
      "rule_id": "R-open-1",
      "problem": "The patch's edited doc comment names the users as 'the discussions box and the review-mode button' but leaves out MergeRequestPersonView.vue:44. A reader changing the words relies on a list that is already wrong, and it goes stale again with each new user.",
      "fix": "Drop the 'Shared by …' sentence; lsp references answers who calls it."
    },
    {
      "file": "frontend/src/ui/MergeRequestsPage.test.ts",
      "line": 243,
      "severity": "nit",
      "rule_id": "R-open-1",
      "problem": "The doc comment on `reviewButton` restates what its name and its toHaveLength(2) uniqueness assertion already say; nothing gets harder.",
      "fix": "Delete the comment."
    }
  ]
}
