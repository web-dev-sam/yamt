# MrReviewStartPickWeb

Agent output (`agent://MrReviewStartPickWeb`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-08T17-43-28-041Z_01a256c0-d629-738a-9f64-088ff15ad3b1/MrReviewStartPickWeb.md), collected 2026-12-08T18:02:18.411Z.

{
  "summary": "Part 1, the defect: not reproduced. On Linux, at start-up timing, the hover text says \"…still loading…\" and rows re-sort as answers land (page probe, WebKit fixture, real app started the launcher's way). Under \"full\" no path drops loading entries. Part 2, owner decision: done. While the review order waits for discussions, the opener shows the page's spinner (LoaderCircle animate-spin, aria-busy) instead of its icon, until every shown row's answer is in. Words unchanged.",
  "files_changed": [
    "frontend/src/ui/MergeRequestReviewMode.vue",
    "frontend/src/ui/MergeRequestsPage.test.ts"
  ],
  "tests_added": [
    {
      "name": "MergeRequestsPage.test.ts the_review_mode_button_spins_until_every_shown_rows_discussions_are_in",
      "proves": "Through the slice and page: off → aria-busy=false, no spin; pick with rows loading → aria-busy=true + animate-spin; all answers in → both gone. Fails before the change."
    }
  ],
  "smoke_evidence": [
    {
      "command": "pnpm -C frontend exec vitest run src/ui/MergeRequestsPage.test.ts -t spins, with the .vue reverted to HEAD, then restored",
      "observed": "Before: × the_review_mode_button_spins_until_every_shown_rows_discussions_are_in, AssertionError: expected '<button type=\"button\" aria-haspopup=\"…' to contain 'aria-busy=\"false\"'. After: Tests 9 passed (9)."
    },
    {
      "command": "pnpm -C frontend typecheck; lint; fmt:check; test",
      "observed": "typecheck exit 0; lint exit 0; fmt: All matched files use the correct format; test: Test Files 319 passed (319), Tests 4913 passed (4913)."
    },
    {
      "command": "Real app before the change: YAMT_LAUNCHER=1 start-app --last-project --glab mr-review-mode; glab/scenario → /tmp copy (discussions sleep 12 s, !90 answered); reload; real click on the opener, then Anna Berg; hover the icon",
      "observed": "t=1310 ms: label and shown tooltip \"…(the discussions of 7 merge requests are still loading; they move when they arrive)\", rows 97 96 95 94 93 92 91 90. At t=15.8 s: tooltip without the note, rows 96 93 91 97 95 94 92 90 (/tmp/rs/real-loading.png, real-sorted.png)."
    },
    {
      "command": "Same app: Clear filters, then the same pick",
      "observed": "Rows 96 93 91 97 95 94 92 90 at once: the same order as the start-up pick (/tmp/rs/real-again.png)."
    },
    {
      "command": "Real app rebuilt with the change, same launcher start and slow scenario; reload, pick Anna Berg at once",
      "observed": "t=1589 ms: aria-busy \"true\", spinner, rows 97…90. t=14.8 s: aria-busy \"false\", rows 96 93 91 97 95 94 92 90. Screenshots: spinner in the opener (/tmp/rs/spin-loading.png), the person icon back (/tmp/rs/spin-done.png)."
    },
    {
      "command": "WebKit fixture: start-fixture --diff --mr list --open-mr; reload, pick Anna Berg at once; then Clear filters + the same pick",
      "observed": "At once: \"(the discussions of 29 merge requests are still loading…)\", then \"Not sorted … !629 could not be read. glab is not logged in\". The same rows 640…601 and words before and after Clear filters (/tmp/rs/fixture-after.png). The fixture fails !629 and !615 on purpose."
    },
    {
      "command": "Throwaway vitest probe (deleted): createMergeRequests(\"full\") + openAtStart over ?mr=list with !629 asked as !630; review(anna) at once",
      "observed": "picked: loading 29, normal order. t+400 ms: re-sorted 635 637 630 636 640 …, loading 19. Then !615 \"glab timed out\" gives failed. The start-up pick and a later pick follow the same rules."
    }
  ],
  "mutation": {
    "command": "just mutants HEAD → \"no Rust changes since HEAD\", \"no TypeScript changes since HEAD\" (only a .vue and a test changed; .vue is not mutated)",
    "survivors": []
  },
  "acceptance_not_run": [
    "macOS Dock start (WKWebView): not available on Linux; the owner's check, SLICES row 2.",
    "Failing-first test for part 1 (the hover text without loading words): the defect does not reproduce, so there is no failing test at any level. The only failing-first test is part 2's."
  ],
  "deviations_from_brief": [
    "Part 2 (a visible sign while the order waits) is the owner's in-scope decision, relayed by Main; the brief's Change did not list it.",
    "Spinner design: the opener's UserRoundSearch is replaced by LoaderCircle size-4 animate-spin with aria-busy, as in MergeRequestRow's running/fetching buttons. Shown while sort is \"sorted\" with loading > 0 (counted over the shown rows). A failed order keeps the red icon.",
    "Real-app runs reload the page after pointing the session's glab/scenario symlink at a /tmp copy (sleep plus an answer for !90). tests/glab is read-only and app-session takes only a scenario name.",
    "Docs: the opener's look changed in a user-visible way. If the docs describe the opener, the docs keeper updates them.",
    "Observed in passing: the review pick is remembered across a reload/restart (storedFilters keeps review). A second start in the same home began already sorted for Anna, with the spinner while loading."
  ],
  "open_risks": [
    {
      "location": "frontend/src/ui/mergeRequestsShown.ts:61-81",
      "risk": "Part 1 unexplained: the owner saw no loading words on hover. Under \"full\", rows with openDiscussions>0 are loading from the tick their page lands, and an order that changes after ~30 s needs those entries. macOS data or timing not seen here may differ."
    },
    {
      "location": "crates/merge-requests/src/discussions.rs:36-38",
      "risk": "Batches of 10 at ~12–23 s each: with many rows that have discussions, the spinner and re-sorting last a minute or more after start."
    },
    {
      "location": "frontend/src/ipc/fixtureMergeRequestDiscussions.ts:28",
      "risk": "?mr=list fails !629 and !615 on purpose, so no fixture run can show the unfiltered list re-sorting in review mode (ipc/ is read-only here)."
    }
  ]
}
