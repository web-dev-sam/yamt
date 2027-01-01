# MrActivityStateR2

Agent output (`agent://MrActivityStateR2`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-31T21-12-25-171Z_01a2cdf2-6753-73bc-b30e-c504e70edacf/MrActivityStateR2.md), collected 2027-01-01T00:36:32.992Z.

{
  "summary": "knip finding 2732 fixed: `ActivityWhat` dropped from the `ipc/index.ts` re-export. It stays exported from `activityDomain.ts` because `fixtureMergeRequestActivity.test.ts` imports it there. `ActivityStatus` in `ui/mergeRequestActivity.ts` is now module-local. Only types changed; behaviour is the same.",
  "files_changed": [
    "frontend/src/ipc/index.ts",
    "frontend/src/ui/mergeRequestActivity.ts"
  ],
  "tests_added": [],
  "smoke_evidence": [
    {
      "command": "pnpm -C frontend unused; echo $?",
      "observed": "$ knip --include exports,types  (no findings)  unused_exit=0"
    },
    {
      "command": "pnpm -C frontend typecheck",
      "observed": "$ vue-tsc -b  (no errors)"
    },
    {
      "command": "pnpm -C frontend lint",
      "observed": "$ oxlint --type-aware && eslint --max-warnings 0 \"src/**/*.vue\"  (no output)"
    },
    {
      "command": "pnpm -C frontend fmt:check",
      "observed": "All matched files use the correct format. Finished in 1283ms on 896 files"
    },
    {
      "command": "pnpm -C frontend test",
      "observed": "Test Files 326 passed (326)  Tests 5040 passed (5040)"
    }
  ],
  "mutation": {
    "command": "just mutants HEAD: mutates index.ts and mergeRequestActivity.ts whole; 103 killed, 6 no-coverage, 1 survived, 0 timeout; done in 1m10s",
    "survivors": [
      "None on changed lines: only types changed, and Stryker makes no type mutants. The 1 survived and 6 no-coverage mutants sit on lines this patch did not touch (5 in ipc/index.ts, 2 in ui/mergeRequestActivity.ts)."
    ]
  },
  "acceptance_not_run": [],
  "deviations_from_brief": [
    "activityDomain.ts not edited: `ActivityWhat` keeps its export there because fixtureMergeRequestActivity.test.ts imports it, which the brief allows."
  ],
  "open_risks": []
}
