# MrReviewListWebCorrectness

Agent output (`agent://MrReviewListWebCorrectness`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-08T10-48-16-838Z_01a25544-b8c6-745e-8a78-20f31eda65ef/MrReviewListWebCorrectness.md), collected 2026-12-08T11:15:52.150Z.

{
  "verdict": "pass",
  "checked": [
    "A: review writes withReview(filters.value, who), only `review` changes, filters.value RK62-gated (mergeRequestFilters.ts:94); old preset fails filters.test.ts:307-323, mergeRequests.test.ts:1933",
    "B: one `text` computed feeds tooltip+aria-label; border sort!==null holds (sort null iff review null, mergeRequestsShown.ts:126); page tests fail with old label or sort icon (:283 split=3)",
    "E: Discussions button in <header> after h2, before ml-auto (MergeRequestsView.vue:179); ref/pressed/disabled unchanged; test :300 fails if outside header. No tests were run",
    "Survivors (/tmp/mrlist-mutants.log): filters.ts:43-56 module literals gate-covered (filters.test.ts:299,342, choices.test.ts:60, #732); :65,:67 kind-check equivalent. All keepable",
    "Tooltip-over-menu risk (ReviewMode.vue:75): not a block. Tip is pointer-events-none, hides on leaving the button and on pointerdown (tooltip.ts:10,78,150); the owner asked for this (part B)",
    "Test-only edits keep old expectations (reviewerReady = old preset); stored-entry test at mergeRequests.test.ts:1912 rewritten to the new rule"
  ],
  "findings": [
    {
      "file": ".omp/run/mutants/MrReviewListWeb.survivors.txt",
      "line": 1,
      "severity": "should",
      "rule_id": "VF7",
      "problem": "The 12 kept survivors are not listed as `file:line mutation` and are kept as 'unchanged lines, not touched by this slice', which is not a VF7 reason. Each does qualify as (a) or (b), so the only harm is that the next reviewer has to redo the log hunt.",
      "fix": "List the 12: filters.ts:43-56 literals as (b) gate-covered (filters.test.ts:299,342, choices.test.ts:60, #732); filters.ts:65,67 as (a) equivalent (other kinds lack username/title)."
    },
    {
      "file": "frontend/src/ui/MergeRequestsPage.test.ts",
      "line": 300,
      "severity": "should",
      "problem": "Acceptance asks the page tests to show focus returning to the Discussions button after Back to list, but no test asserts focus (the SSR test checks aria-pressed only). The only evidence is the WebKit smoke, so a header edit that drops `ref=\"discussionsButton\"` would pass CI.",
      "fix": "Add a DOM-mounted test that clicks the header Discussions button, leaves the view, and asserts document.activeElement is that button."
    }
  ]
}
