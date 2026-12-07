# CorrectnessReviewMrListFixes

Agent output (`agent://CorrectnessReviewMrListFixes`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-07T11-28-34-760Z_01a25043-41c8-70d7-9791-3f127c29f649/CorrectnessReviewMrListFixes.md), collected 2026-12-07T11:50:17.938Z.

{
  "verdict": "pass",
  "checked": [
    "A: searchOf clearAll overrides shown's (PersonView has none); calls shown.clearAll (review mode ends) then empties search; search field is controlled. Tests at mergeRequests.test.ts:1600,1624 fail on kept search",
    "Toasts: replace drops+appends, cap slice(-4), replaced/dropped timers cleared; tests pin 7999/8000 ms, cap, getTimerCount after dismiss/replace/drop, refusal never closes",
    "Writers clear the busy row before report/show; failed calls show no toast (asserted); words via rowReplyText/openReplyText unchanged; no reader of removed replied/refused variants",
    "Page test throws with no toast; split(text)==2 catches a row line returning (rows render via v-for, View:303); checks role=alert, !624, title, error colour",
    "Survivors: toasts.ts:34 and :44 are VF7 (a) equivalent (no-op clearTimeout; ids stay unique). Unchanged-line survivors follow repo convention; run covers both named files",
    "Accepted deviations: replied callback (PM5 cycle), drop-and-append, title from rows, clearable on slice. Tokens exist in all themes; z-30 sits above z-20 overlays; WebKit smoke covers dark/light"
  ],
  "findings": []
}
