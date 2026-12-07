# BoundaryReviewMrToastTiming

Agent output (`agent://BoundaryReviewMrToastTiming`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-07T11-28-34-760Z_01a25043-41c8-70d7-9791-3f127c29f649/BoundaryReviewMrToastTiming.md), collected 2026-12-07T13:47:50.209Z.

{
  "verdict": "pass",
  "checked": [
    "Ownership: the commit touches owned files, plus MergeRequestsPage.test.ts. Main granted that file mid-slice, because runAllTimersAsync now fires the 5 s close. Accepted.",
    "Contract: SUCCESS_SHOWN_MS 2_000 and REFUSAL_SHOWN_MS 5_000 sit together (mergeRequestToasts.ts:5-6). One setTimeout picks the duration from `refused` (:53-61). The cap, replace and forget() are unchanged.",
    "State: createToasts is still the only writer of `toasts`, and its timers are private. state.md:77, tree.md:300 and architecture.md:1903 already say 2 s/5 s. No new import edges (PM2, PM3, PM10). MergeRequestToasts.vue has no timing.",
    "Decision record: plan §2 #207 (plan.md:239) and request B rule 3 (:31-33) already state 2 s, 5 s and that × closes either. No DR1 contradiction. Open risk 2 is resolved in HEAD.",
    "Tests: the old 'a refusal stays' assertions were rewritten (2 s/5 s, a dismissed refusal, a refusal replaced at 4 999 ms, 4 timers after the drop). Copying the constants into the test follows the file's convention.",
    "Comments: no new code comments. The AGENTS.md toast sentence describes behaviour and cites the owner's decision, like the rows around it."
  ],
  "findings": [
    {
      "file": "docs/architecture.md",
      "line": 2498,
      "severity": "should",
      "problem": "The Toasts paragraph still says `SUCCESS_SHOWN_MS` is 8 s and a refusal has 'no timer' (:2498-2504). That contradicts §5.1 (:1903), the plan row and the code, so a reader who lands here gets the old rule. As the app grows, the doc copies keep drifting apart.",
      "fix": "Docs keeper: change :2498-2499 to 'closes a success after `SUCCESS_SHOWN_MS` 2 s and a refusal after `REFUSAL_SHOWN_MS` 5 s', and drop 'and no timer' at :2504."
    },
    {
      "file": "frontend/src/ui/MergeRequestsPage.test.ts",
      "line": 179,
      "severity": "should",
      "problem": "`advanceTimersByTimeAsync(4_000)` is an unnamed number that silently relies on two other files' timings: it must exceed the fixture's 1 s Resolve pause (OPEN_PAUSE_MS) and stay under the 5 s refusal lifetime. The file already names its pause (PAUSE_MS), and this test breaks with no hint if either timing changes.",
      "fix": "Add a named `const RESOLVE_PAUSE_MS = 1_000;` next to PAUSE_MS, with a name that states it is the fixture's Resolve pause, and advance by that instead of 4_000."
    }
  ]
}
