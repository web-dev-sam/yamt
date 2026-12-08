# MrLaunchWebCorrectness

Agent output (`agent://MrLaunchWebCorrectness`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-08T10-48-16-838Z_01a25544-b8c6-745e-8a78-20f31eda65ef/MrLaunchWebCorrectness.md), collected 2026-12-08T12:46:57.207Z.

{
  "verdict": "pass",
  "checked": [
    "Words match the brief: noProjectText.ts (3 reasons), problemText prefix, AiOff, AI_ANSWER_TEXT, AI_SWITCH_TEXT hint, start-app --ai refusal. Pinned by problemText/rangeAiView/args tests.",
    "setAi through ChunkSource, tauri.ts (bindings.ts:32), fixtureSettings, settings.ts (stored/same/adopt). Dropping ai anywhere fails setAi_sends…, a_load_whose_only_difference_is_the_ai… or setAi_replaces….",
    "openAtStart reports only for page+none. startScreen and store tests fail on the old code; looking pinned. No reader of kind==='none' left. windowStartSteps, info log, fixture const accepted.",
    "Survivors startScreen.ts:33 (case removed; case \"\") are correctly kept as VF7 (a) equivalent: looking is the last case, so both fall to the function's end and return.",
    "app-session: --last-project refuses repo/range/fresh-repo/diff/mr (--dir/--review-of earlier); --glab ok; fixture --ai unchanged; --open-mr alone → ?diff&open=mergeRequests.",
    "fences flake not from the patch: real-tree test alone 2005 ms, 0 violations. Vitest 5.0.3 fails a sync test past its 5000 ms default (deadline.exceeded()), so 6464 ms under load timed out. Flake predates patch."
  ],
  "findings": [
    {
      "file": "frontend/scripts/app-session/start.ts",
      "line": 92,
      "severity": "should",
      "rule_id": "VF7",
      "problem": "The changed `case \"lastProject\": return null` (Acceptance 'no repo') has no test: start.ts is 0/151 covered, and its no-coverage mutants are missing from the survivors list. The test titled '…makes no repository' checks only startFolder and appArgs, so grouping lastProject with fresh or dir passes. Nothing will pin which openings make a repository.",
      "fix": "Move the which-opening-makes-a-repository decision into startArgs.ts and test it there, or keep the mutants as (b) gate-covered by `pnpm typecheck` and rename the overclaiming test."
    },
    {
      "file": "frontend/src/ui/startScreen.ts",
      "line": 19,
      "severity": "nit",
      "problem": "openAtStart's parameter `report` (one argument) shadows the imported `report(target, problem)` that windowStartSteps uses in the same file. A reader or a later edit can pick the wrong one. Nothing gets harder as the app grows.",
      "fix": "Rename the parameter (e.g. `say`) or import problem.ts's report as `reportTo`."
    }
  ]
}
