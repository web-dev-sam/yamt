# MrActivityStateR1Correctness

Agent output (`agent://MrActivityStateR1Correctness`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-31T21-12-25-171Z_01a2cdf2-6753-73bc-b30e-c504e70edacf/MrActivityStateR1Correctness.md), collected 2026-12-31T23:45:19.415Z.

{
  "verdict": "pass",
  "checked": [
    "2716 fixed: '7dx' added to a_broken_stored_choice_reads_as_off (activity.test.ts:153). Without DAYS_WORD's `$` (activity.ts:47) it would read as 7 days, so the anchor mutant now dies.",
    "2717 fixed: BEN.commits = 633. Row 633's author is cycled(PEOPLE, 8) = chiara (fixtureMergeRequestData.ts:278). Ben's commits are DAY_MS old, in range, and the test pins [633,[DAY_MS]] plus titles.",
    "No behaviour change: activityViewer equals the old viewerOfChoice, and the queue username equals the old chosenUsername in every case (me-username, null me). The new activityViewer test covers each branch.",
    "Refresh reaches both views: one write of viewReplaced (mergeRequests.ts:269), person then activity as before. mergeRequests.test.ts:2112 would catch the activity's rowsReplaced being dropped.",
    "Open risk accepted: `...state` into createRerequests/createPeopleChanges can't collide today. Their Deps are {source,report,replaced} and {source,replaced}, and the explicit replaced overrides.",
    "VF7: activity.ts:116 choice?.name→choice.name is a valid (a) equivalent: name() runs only when choice is non-null, and vue-tsc rejects it too. BEN→{} is reported as killed by hand. Stale docs go to the docs keeper."
  ],
  "findings": []
}
