# MrToastTiming

Agent output (`agent://MrToastTiming`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-07T11-28-34-760Z_01a25043-41c8-70d7-9791-3f127c29f649/MrToastTiming.md), collected 2026-12-07T13:46:44.163Z.

{
  "summary": "Merge-request toasts now all close by themselves: a success after 2 s (`SUCCESS_SHOWN_MS = 2_000`), a refusal after 5 s (`REFUSAL_SHOWN_MS = 5_000`). The two constants sit together, and one `setTimeout` picks the duration from `refused`. × closes a toast at once, as before. Replacing a toast, the four-toast cap, and clearing the timer on dismiss, replace or drop are unchanged. The old \"a refusal stays\" tests were rewritten to the new rule. The toast sentence in ui/AGENTS.md now gives the new timings.",
  "files_changed": [
    "frontend/src/ui/mergeRequestToasts.ts",
    "frontend/src/ui/mergeRequestToasts.test.ts",
    "frontend/src/ui/MergeRequestsPage.test.ts",
    "frontend/src/ui/AGENTS.md"
  ],
  "tests_added": [
    {
      "name": "a success closes by itself after 2 s, a refusal after 5 s (catches a missing, early or swapped timer)",
      "proves": "A success is still shown at 1 999 ms and gone at 2 000 ms; a refusal is still shown at 4 999 ms and gone at 5 000 ms; no timers are left afterwards (rewrites the old 'a refusal stays' test)."
    },
    {
      "name": "dismiss closes only its toast and clears its timer, a refusal's too",
      "proves": "Dismissing a success leaves only the refusal's timer running; dismissing the refusal clears its timer too (timer count 1, then 0)."
    },
    {
      "name": "a replaced or dropped toast's timer is cleared, so it never closes its successor",
      "proves": "A refusal replaced at 4 999 ms leaves one timer, and its successor is still shown 1 ms later. A refusal the cap drops loses its timer (4 timers, not 5)."
    }
  ],
  "smoke_evidence": [
    {
      "command": "pnpm -C frontend typecheck; lint; fmt:check; test",
      "observed": "typecheck exit 0 (tc=0); lint exit 0 (oxlint --type-aware && eslint); fmt:check: All matched files use the correct format; test: Test Files 319 passed (319), Tests 4881 passed (4881)"
    },
    {
      "command": "pnpm -C frontend exec vitest run src/ui/mergeRequestToasts.test.ts",
      "observed": "Test Files 1 passed (1), Tests 6 passed (6)"
    },
    {
      "command": "just app-session start-fixture --name tt --diff --mr list --open-mr --size 1280x800; click 'Resolve conflicts of !624'; poll the toasts in the page's <ol>",
      "observed": "click at 50.21; 51.78: alert:!624 Speed up the board query Your local feature/fixture-624 has commits… still shown at 55.68, gone at 56.24. Shown for about 4.5–5 s by the polling's resolution."
    },
    {
      "command": "click 'Resolve conflicts of !640'; poll the toasts",
      "observed": "click at 03.23; 04.51: status:!640 Snooze a reminder Merging main into feature/fixture-640 in a new wi… still shown at 06.10, gone at 06.41. Shown for about 1.6–2.4 s by the polling's resolution. Session stopped (webdriver and vite stopped, folder removed)."
    }
  ],
  "mutation": {
    "command": "just mutants HEAD → Rust: no changes; Stryker on mergeRequestToasts.ts: 38 mutants, 36 killed, 2 survived, 0 no coverage, score 94.74%",
    "survivors": [
      "frontend/src/ui/mergeRequestToasts.ts:35 `timers.delete(id)` removed — equivalent; not a changed line: the stale entry is only ever passed to clearTimeout, which does nothing on a timer that already fired or was cleared",
      "frontend/src/ui/mergeRequestToasts.ts:45 `shownCount += 1` → `-= 1` — equivalent; not a changed line: ids stay unique either way"
    ]
  },
  "acceptance_not_run": [],
  "deviations_from_brief": [
    "frontend/src/ui/MergeRequestsPage.test.ts:179 (Main granted ownership mid-slice): `await vi.runAllTimersAsync()` became `await vi.advanceTimersByTimeAsync(4_000)`. Running all timers now also fired the new 5 s close of the refusal toast, so the test, and Stryker's dry run with it, failed.",
    "AGENTS.md toast sentence: dropped 'stays until closed' and added that × 'closes either at once', citing owner 2026-12-07."
  ],
  "open_risks": [
    {
      "location": "frontend/src/ui/MergeRequestsPage.test.ts:179",
      "risk": "The fixed 4 000 ms depends on the fixture's pauses (OPEN_PAUSE_MS 1 000; the toast appears at about 1 s and closes at about 6 s). If the fixture pauses grow past about 4 s, this test breaks."
    },
    {
      "location": "docs/plan.md §2 #207, docs/slices/request-mr-list-fixes.md B rule 3",
      "risk": "Both still give the old timings (success 8 s, error until ×). They are the orchestrator's docs and were not edited here."
    }
  ]
}
