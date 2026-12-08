# MrLaunchWebBoundary

Agent output (`agent://MrLaunchWebBoundary`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-08T10-48-16-838Z_01a25544-b8c6-745e-8a78-20f31eda65ef/MrLaunchWebBoundary.md), collected 2026-12-08T12:45:44.014Z.

{
  "verdict": "pass",
  "checked": [
    "windowStartSteps (open risk): accepted. 2 callers; replaces the [loadSettings(), openAtStart(…)] list both stores had; openAtStart keeps its Contract signature and tests; binds report like windowMergeRequests",
    "Ownership: all 46 source/test files are in Owned or the accepted grants (5 fixture test files, ui/noProjectText.ts); bindings.ts, main.ts, MergeRequest*.vue, agent/, crates/ untouched",
    "State: project only by findProject (mergeRequests.ts:159), initial looking; settings.ai only via adopt; window problem via problem.ts report (store-owned, as windowMergeRequests); state.md/tree.md rows left for docs keeper",
    "Fences: noProjectText.ts imports only ../ipc; AiSetting/aiText not in AI_FILES per brief (MergeRequest* already import aiText RETRY); no MergeRequest*/startScreen import of a window root or lsp (PM7/PM9/PM10)",
    "Contract: setAi on 3 seams; Ai/NoProject aliases; SettingsInUse.ai off + Pick; ProjectState; Problem openMergeRequests; words exact in noProjectText, problemText, rangeThreadText, aiText; no stale --ai in src or AGENTS",
    "app-session: --ai refused before opening(); lastProject exhaustive in appArgs/repoFolder; startFolder gives session folder; --glab allowed; --dir/--review-of keep their refusals; USAGE names all three"
  ],
  "findings": [
    {
      "file": "frontend/src/ui/startScreen.ts",
      "line": 19,
      "severity": "should",
      "problem": "openAtStart's parameter `report` shadows the `report` imported from problem.ts on line 3. In this 50-line file, `report(...)` calls the callback in openAtStart but problem.ts's writer in windowStartSteps, so every later edit makes the reader check which one is in scope.",
      "fix": "Rename openAtStart's parameter to `problems`, the name rangeStore.ts createState gives the same closure. TS parameter names are not part of the Contract's type.",
      "rule_id": "principles-2"
    },
    {
      "file": "frontend/src/ui/startScreen.ts",
      "line": 39,
      "severity": "should",
      "problem": "`target: Parameters<typeof report>[0]` derives the parameter's type from another function's signature, where mergeRequestsStore.ts names the same shape `WindowRefs`. A reader has to open problem.ts to learn that the helper needs only `{ problem: ShallowRef<Problem | null> }`. Nothing else gets harder as the app grows.",
      "fix": "Type it `{ readonly problem: ShallowRef<Problem | null> }`, or export problem.ts's `Target` (line 121) and use it here.",
      "rule_id": "TS"
    }
  ]
}
