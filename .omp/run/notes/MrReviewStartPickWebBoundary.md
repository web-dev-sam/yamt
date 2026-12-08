# MrReviewStartPickWebBoundary

Agent output (`agent://MrReviewStartPickWebBoundary`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-08T17-43-28-041Z_01a256c0-d629-738a-9f64-088ff15ad3b1/MrReviewStartPickWebBoundary.md), collected 2026-12-08T18:07:01.071Z.

{
  "verdict": "pass",
  "checked": [
    "Ownership: only MergeRequestReviewMode.vue and MergeRequestsPage.test.ts changed, both in Owned. The spinner is the owner's decision on SLICES.md, and the implementer listed it as a deviation. Accepted.",
    "Boundaries: the only new import is ~icons/lucide/loader-circle in ui/ (PM3/PM10 ok). No new state or writer: `waiting` is a computed over the `reviewSort` prop, computed in shownOf (state.md:80).",
    "Copied rule: no second source of truth. `waiting` (loading > 0) and loadingText (reviewOrder.ts:82) read the one count from reviewOrdered (reviewOrder.ts:78), so the spinner and the words move together.",
    "Spinner markup and aria-busy follow the page's existing busy pattern (MergeRequestPersonMenu.vue:49-54, MergeRequestRow.vue:238-243). There is no shared component to reuse.",
    "No comments added. VU2 order kept (computed before defineExpose). VU6: the template uses only the computed. A failed order has no `loading`, so it keeps the red UserRoundSearch.",
    "Open risks accepted: part 1 not reproduced, batch timing is in crates/, the fixture fails !629/!615 on purpose, and macOS is the owner's check (SLICES row 2)."
  ],
  "findings": [
    {
      "file": "frontend/src/ui/MergeRequestReviewMode.vue",
      "line": 64,
      "severity": "should",
      "rule_id": "principles §2",
      "problem": "The button's own tooltip says 'most discussions waiting for you', and reviewOrder.ts's `reviewFirst` uses a local `waiting` to mean the same thing. Here `waiting` means the opposite subject: the order is waiting for discussions. A reader adding to this button will confuse the two.",
      "fix": "Rename the computed to `loading`, after `sort.loading`, which is the name the page already uses for its other busy spinners (MergeRequestsView.vue `loading`)."
    },
    {
      "file": "frontend/src/ui/MergeRequestsPage.test.ts",
      "line": 286,
      "severity": "should",
      "problem": "The new test copies the neighbouring test's setup (Reviewer = Anna, Draft = ready, pick, advance) and renders the same early and late buttons again. The Reviewer and Draft filters have nothing to do with the spinner, so a reader may think the spinner depends on them. Each further button state would add another copy.",
      "fix": "Move the aria-busy/animate-spin assertions into the early/late checks of the_review_mode_button_takes_the_order_words_with_and_without_loading_rows, and the off check into ..._reads_review_mode_while_off. Then delete the new test."
    },
    {
      "file": ".omp/skills/project-map/tree.md",
      "line": 315,
      "severity": "should",
      "rule_id": "PM6",
      "problem": "tree.md:315, docs/architecture.md:2583 and frontend/src/ui/AGENTS.md:85 still describe the button as only `user-round-search`. Plan §2 #209 has no note for the owner's spinner decision either. The next reader of the map will not find the busy state. The brief made AGENTS.md read-only.",
      "fix": "In the docs-keeper pass, add 'LoaderCircle animate-spin and aria-busy while sort is sorted with loading > 0' to those three places. The orchestrator records the owner's decision as an amendment note on plan §2 #209 (DR5)."
    }
  ]
}
