# CorrectnessReviewMrToastTiming

Agent output (`agent://CorrectnessReviewMrToastTiming`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-07T11-28-34-760Z_01a25043-41c8-70d7-9791-3f127c29f649/CorrectnessReviewMrToastTiming.md), collected 2026-12-07T13:48:00.464Z.

{
  "verdict": "pass",
  "checked": [
    "mergeRequestToasts.ts:53-61: every toast gets one setTimeout, duration from refused; constants 2_000/5_000 side by side at :5-6. Replace, cap 4 and forget on dismiss/replace/drop unchanged.",
    "test.ts:69-81 checks 1999/2000 and 4999/5000 ms. Fails if a constant moves by 1 ms, the durations swap, the condition is constant, or the timer is gone. The old 'refusal stays' test was rewritten.",
    "Timer counts 1/0/1/4 at test.ts:91,94,111,120 fail if forget() is removed from dismiss or the forget(gone.id) loop is removed. Replace, dismiss and drop of a refusal are each covered.",
    "Both kept survivors are valid VF7(a). Without timers.delete a stale handle only reaches clearTimeout and WebKit does not reuse timer ids. With shownCount -= 1 ids stay unique, and a negative :key works (Toasts.vue:19).",
    "Deviation accepted: Page.test.ts:179 advances 4000 ms. The toast shows at 1 s (OPEN_PAUSE_MS) and closes at about 6 s; a pause over 4 s would hang loudly. mergeRequests.test.ts reads toasts right after the reply.",
    "The docs open risk is resolved: plan #207, architecture.md:1903/2498, state.md:77, tree.md:300 and AGENTS.md:89 all say 2 s/5 s. Smoke times fit: refusal 4.5-5.0 s, success 1.9-2.2 s. No risk-register row covers this; no test run."
  ],
  "findings": []
}
