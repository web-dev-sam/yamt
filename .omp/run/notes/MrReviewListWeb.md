# MrReviewListWeb

Agent output (`agent://MrReviewListWeb`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-08T10-48-16-838Z_01a25544-b8c6-745e-8a78-20f31eda65ef/MrReviewListWeb.md), collected 2026-12-08T11:13:22.220Z.

{
  "summary": "A: review pick sets only `filters.review` via core `withReview(filters, who)` (spread-and-set like `withDraft`); `reviewing` preset removed. B: `MergeRequestReviewSort.vue` deleted; `MergeRequestReviewMode.vue` takes `sort`+`viewer`, one computed gives tooltip/aria-label (REVIEW_MODE / reviewSortedText / reviewFailedText), icon `text-problem-error` when failed; `active` prop dropped (border from `sort !== null`). E: Discussions button moved into the header right of the title.",
  "files_changed": [
    "frontend/src/mergeRequests/internal/filters.ts",
    "frontend/src/mergeRequests/internal/filters.test.ts",
    "frontend/src/mergeRequests/index.ts",
    "frontend/src/mergeRequests/AGENTS.md",
    "frontend/src/ui/mergeRequestFilters.ts",
    "frontend/src/ui/mergeRequestFilters.test.ts",
    "frontend/src/ui/MergeRequestReviewMode.vue",
    "frontend/src/ui/MergeRequestReviewSort.vue (deleted)",
    "frontend/src/ui/MergeRequestsView.vue",
    "frontend/src/ui/mergeRequestsText.ts",
    "frontend/src/ui/mergeRequests.test.ts",
    "frontend/src/ui/MergeRequestsPage.test.ts",
    "frontend/src/ui/MergeRequestFilter.test.ts",
    "frontend/src/ui/MergeRequestDiscussionsBox.test.ts",
    "frontend/src/ui/AGENTS.md",
    "frontend/src/ipc/fixtureMergeRequestDiscussions.test.ts"
  ],
  "tests_added": [
    {
      "name": "filters.test.ts a_review_pick_keeps_every_filter_and_sets_only_the_order",
      "proves": "withReview with Assignee, Reviewer (excluded), Label, Draft set keeps each and sets only review; rows passing unchanged"
    },
    {
      "name": "filters.test.ts a_review_pick_with_no_filters_sets_only_the_order",
      "proves": "pick on NO_FILTERS gives NO_FILTERS + review only"
    },
    {
      "name": "filters.test.ts a_filter_edit_keeps_the_review_order (rewritten)",
      "proves": "edits after a pick keep review (no preset)"
    },
    {
      "name": "mergeRequestFilters.test.ts review_keeps_the_stored_filters_and_stores_only_the_review_word (renamed from preset test)",
      "proves": "stored Reviewer/Draft/Assignee/Label kept, only `review` word added; clearAll removes the entry"
    },
    {
      "name": "mergeRequestFilters.test.ts review_with_no_filters_stores_the_review_word_alone",
      "proves": "stored entry is four empty keys + review"
    },
    {
      "name": "mergeRequests.test.ts a_review_pick_keeps_every_filter_and_the_search_and_sets_only_the_order",
      "proves": "slice pick keeps filters and search, same row set, sorted; clearAll gives NO_FILTERS and reviewSort null"
    },
    {
      "name": "MergeRequestsPage.test.ts the_review_mode_button_reads_review_mode_while_off",
      "proves": "button tooltip/name REVIEW_MODE, no primary border, no error colour"
    },
    {
      "name": "MergeRequestsPage.test.ts the_review_mode_button_takes_the_order_words_with_and_without_loading_rows",
      "proves": "tooltip/name = reviewSortedText with loading>0 then 0; words appear only on the button (no sort icon)"
    },
    {
      "name": "MergeRequestsPage.test.ts the_review_mode_button_names_a_failed_row_in_the_error_colour",
      "proves": "failed: reviewFailedText with discussionsFailedText, icon text-problem-error"
    },
    {
      "name": "MergeRequestsPage.test.ts the_discussions_button_sits_in_the_header_right_of_the_title_and_opens_the_view",
      "proves": "button in <header> after the h2, before ml-auto group, absent from filter row; pressed true when view open, false after leaving"
    }
  ],
  "smoke_evidence": [
    {
      "command": "pnpm -C frontend typecheck && lint && fmt:check && sfc-order && unused",
      "observed": "vue-tsc -b clean; oxlint+eslint no errors; 'All matched files use the correct format.'; sfc-order and knip clean"
    },
    {
      "command": "pnpm -C frontend test",
      "observed": "Test Files 319 passed (319); Tests 4888 passed (4888)"
    },
    {
      "command": "just app-session start-fixture --name rl --diff --mr list --open-mr --size 1280x800; Drafts, Assignee anna, Review mode → Ben Okafor (dark)",
      "observed": "filters: [\"Assignee: anna\",\"Clear the Assignee filter\",\"Reviewer\",\"Label\",\"Sorted for Ben Okafor's review: soonest due date first, …\",\"Clear filters\",\"All\",\"Drafts[on]\",\"Ready\"]; Reviewer untouched"
    },
    {
      "command": "Draft All while in review mode (dark); hover button; shot /tmp/rl/dark-hover.png",
      "observed": "rows [!624,!639,!614,!634,!619,!604] (review order, not newest first); tooltip 'Sorted for Ben Okafor's review: soonest due date first, then most discussions waiting for Ben Okafor, …'"
    },
    {
      "command": "Clear filters (dark); hover; shot /tmp/rl/dark-off-hover.png",
      "observed": "[\"Assignee\",\"Reviewer\",\"Label\",\"Review mode\",\"All[on]\",\"Drafts\",\"Ready\"]; tooltip 'Review mode'"
    },
    {
      "command": "click Discussions, then Back to list",
      "observed": "header: Discussions aria-pressed true; after Back to list activeElement 'Discussions', inHeader true, pressed false"
    },
    {
      "command": "light (data-theme=light): Drafts, Assignee Me, Review mode → Anna Berg; shot /tmp/rl/light-hover.png; Clear filters; shot /tmp/rl/light-cleared.png",
      "observed": "filters [\"Assignee: Me\",…,\"Sorted for Anna Berg's review: …\",…,\"Drafts[on]\"]; Reviewer untouched; tooltip shows words; after Clear: \"Review mode\", \"All[on]\"; Discussions right of title"
    },
    {
      "command": "Review mode → Me with no filters (dark); shot /tmp/rl/dark-failed.png",
      "observed": "red user-round-search icon; tooltip 'Not sorted for your review: the discussions of !629 could not be read. glab is not logged in: …'"
    }
  ],
  "mutation": {
    "command": "just mutants HEAD (filters.ts, mergeRequestFilters.ts, mergeRequestsText.ts): 432 killed, 0 timeout, 12 survived, 16 no coverage; score 93.91%",
    "survivors": []
  },
  "acceptance_not_run": [],
  "deviations_from_brief": [
    "Main granted ownership of frontend/src/ipc/fixtureMergeRequestDiscussions.test.ts: local `reviewerReady(who)` preset (Reviewer included + Ready) replaces the removed `reviewing` in the_review_orders_the_smoke_expects; expected orders unchanged.",
    "Main granted ownership of frontend/src/ui/MergeRequestFilter.test.ts: pickerMenu passes `sort: null, viewer: { kind: \"me\", username: null }` instead of `active: false`.",
    "Main granted ownership of frontend/src/ui/mergeRequestFilters.test.ts: preset test rewritten and renamed to review_keeps_the_stored_filters_and_stores_only_the_review_word, plus review_with_no_filters_stores_the_review_word_alone.",
    "Main granted ownership of frontend/src/ui/MergeRequestDiscussionsBox.test.ts: two tests set Reviewer=Me and Ready explicitly before `slice.review(me)`; expectations unchanged.",
    "Per Main: `active` prop of MergeRequestReviewMode dropped; border-primary derived from `sort !== null` (reviewSort null exactly when filters.review null, mergeRequestsShown.ts:130).",
    "The preset's replacement is core `withReview(filters, who)` (exported from mergeRequests/index.ts), next to `withDraft`; the review-mode text lives as a computed in MergeRequestReviewMode.vue (mergeRequestsText.ts is at 299 of 300 max lines).",
    "Light-theme WebKit check: theme switched by setting document.documentElement.dataset.theme='light' (the Settings gear was covered by the MR page in the fixture), not via the Settings page.",
    "frontend/src/ui/AGENTS.md: added a sentence describing the page header (Back, title, Discussions, age/Refresh).",
    "Docs outside the two AGENTS.md (architecture.md §2537-2551/1901/2816, project-map tree.md/state.md, plan §2) still name `reviewing` and MergeRequestReviewSort.vue — the orchestrator's."
  ],
  "open_risks": [
    {
      "location": "frontend/src/ui/MergeRequestReviewMode.vue:75",
      "risk": "The hover menu opens on pointer enter, and the long sorted/failed tooltip now covers its first 2–3 items while the pointer rests on the button (seen in dark-hover.png, dark-failed.png)."
    },
    {
      "location": "frontend/src/mergeRequests/internal/filters.ts:43-67",
      "risk": "12 surviving mutants on unchanged lines (NO_FILTERS literals, FILTER_NAMES, sameValue conditions); not touched by this slice."
    }
  ]
}
