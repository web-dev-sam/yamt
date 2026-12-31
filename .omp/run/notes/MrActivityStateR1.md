# MrActivityStateR1

Agent output (`agent://MrActivityStateR1`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-31T21-12-25-171Z_01a2cdf2-6753-73bc-b30e-c504e70edacf/MrActivityStateR1.md), collected 2026-12-31T23:43:51.445Z.

{
  "summary": "Findings 2713–2717 are fixed and the frontend gate is green. Core `viewerNamed` (discussions.ts) now holds the viewer rule. `viewerOf` and the new `activityViewer(choice, me)` both use it, and the activity's queue username comes from that one viewer. `createMergeRequests` sets `state.viewReplaced` once, from `viewsOf`, which calls the person view's and the activity's `rowsReplaced`. The queue's new `refreshed(queue)` owns the refresh reset. '7dx' is added to the broken-choice test, and ben's commits moved to !633 (chiara's row).",
  "files_changed": [
    "frontend/src/mergeRequests/internal/discussions.ts",
    "frontend/src/mergeRequests/internal/activity.ts",
    "frontend/src/mergeRequests/internal/activity.test.ts",
    "frontend/src/mergeRequests/index.ts",
    "frontend/src/ui/mergeRequestActivity.ts",
    "frontend/src/ui/mergeRequestActivityQueue.ts",
    "frontend/src/ui/mergeRequests.ts",
    "frontend/src/ipc/fixtureMergeRequestActivity.ts",
    "frontend/src/ipc/fixtureMergeRequestActivity.test.ts"
  ],
  "tests_added": [
    {
      "name": "the_activity_viewer_is_me_while_off_or_for_my_own_username",
      "proves": "activityViewer: Off and Me read as me (null me too), a person whose username is me reads as Me, a person is named by the kept name, else by the username"
    },
    {
      "name": "a_broken_stored_choice_reads_as_off: { person: 'me', range: '7dx' }",
      "proves": "text after <n>d makes the stored choice read as Off (the end anchor in DAYS_WORD)"
    },
    {
      "name": "anna_and_ben_have_their_own_entries (updated)",
      "proves": "ben's in-range commits (1 day old) are on !633, another author's row"
    }
  ],
  "smoke_evidence": [
    {
      "command": "pnpm -C frontend typecheck",
      "observed": "$ vue-tsc -b — exit 0, no errors"
    },
    {
      "command": "pnpm -C frontend lint",
      "observed": "lint=0 (oxlint --type-aware && eslint --max-warnings 0)"
    },
    {
      "command": "pnpm -C frontend fmt:check",
      "observed": "All matched files use the correct format. Finished in 1299ms on 891 files"
    },
    {
      "command": "pnpm -C frontend test",
      "observed": "Test Files  325 passed (325)  Tests  5017 passed (5017)"
    },
    {
      "command": "wc -l frontend/src/ui/mergeRequests.ts",
      "observed": "299. createMergeRequests passes max-lines-per-function 40 (lint green)"
    },
    {
      "command": "git diff --stat (person view files)",
      "observed": "mergeRequestPersonView.ts and its test are untouched, so the person view tests assert what they did before"
    },
    {
      "command": "BEN = {} applied by hand; npx vitest run src/ipc/fixtureMergeRequestActivity.test.ts; file restored afterwards",
      "observed": "× anna_and_ben_have_their_own_entries — Tests 1 failed | 10 passed, so the static survivor at line 37 is killed"
    }
  ],
  "mutation": {
    "command": "just mutants HEAD — 764 killed, 75 survived, 4 no coverage; almost all survivors are on lines this round did not change",
    "survivors": [
      "frontend/src/mergeRequests/internal/activity.ts:116 `choice?.name` → `choice.name` — equivalent: when choice is null, person is null, so viewerNamed returns Me and never calls name; the typecheck also rejects it",
      "frontend/src/ipc/fixtureMergeRequestActivity.ts:37 BEN → {} — killed by hand: the runner only reported this static module constant as surviving; applied by hand, anna_and_ben_have_their_own_entries fails"
    ]
  },
  "acceptance_not_run": [],
  "deviations_from_brief": [
    "mergeRequests.ts: to stay ≤300 lines, peopleOf now spreads `...state` into createRerequests and createPeopleChanges instead of naming source and report. A one-line `type Views` alias was added.",
    "2714: viewsOf (replacing personViewOf) builds the person view and the activity and returns one combined rowsReplaced. createMergeRequests assigns it to state.viewReplaced, its only write. Setting both calls inline would have pushed createMergeRequests over 40 lines.",
    "activityOf no longer takes viewReplaced and returns `Activity & { rowsReplaced }`. That is compatible for the window slice: the type gains a field, nothing is renamed or removed.",
    "Docs not owned and now stale, for the docs keeper: .omp/skills/project-map/state.md row 99 ('spread into the slice through personViewOf', and viewReplaced's writer); ui/AGENTS.md and mergeRequests/AGENTS.md should name viewsOf, viewerNamed, activityViewer and refreshed."
  ],
  "open_risks": [
    {
      "location": "frontend/src/ui/mergeRequests.ts:132,138",
      "risk": "`...state` passes the whole store state into createRerequests and createPeopleChanges. Today they read only source, report and replaced, but a field later added to their Deps with the same name as a State field would be filled silently."
    }
  ]
}
