# MrCopyBranchWeb

Agent output (`agent://MrCopyBranchWeb`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-21T08-34-25-773Z_01a297bc-d96d-757b-8965-8fe0f3ad2402/MrCopyBranchWeb.md), collected 2026-12-21T09:02:31.143Z.

{
  "summary": "Each merge-request row now has a copy button right after its `!iid · created …` meta line and before the labels (`MergeRequestBranchCopy.vue`). It copies `row.sourceBranch` through `useBranchCopy.ts`, which uses `copyOrSelect`. On success it shows a check with `Copied <branch>` for SUCCESS_SHOWN_MS (2 s); on failure, the copy icon in the error colour with `Copy failed`. Each click restarts the timer, and the timer is cleared when the row goes away. The words live in the new `mergeRequestBranchText.ts`. Fixture rows get distinct bare branch names (`<iid>-<title slug>`).",
  "files_changed": [
    "frontend/src/ui/MergeRequestBranchCopy.vue",
    "frontend/src/ui/useBranchCopy.ts",
    "frontend/src/ui/useBranchCopy.test.ts",
    "frontend/src/ui/mergeRequestBranchText.ts",
    "frontend/src/ui/mergeRequestBranchText.test.ts",
    "frontend/src/ui/MergeRequestRow.vue",
    "frontend/src/ui/MergeRequestsPage.test.ts",
    "frontend/src/ui/mergeRequestToasts.ts",
    "frontend/src/ui/AGENTS.md",
    "frontend/src/ipc/fixtureMergeRequestData.ts",
    "frontend/src/ipc/fixtureMergeRequestData.test.ts",
    "frontend/src/ipc/mergeRequestDomain.test.ts",
    "frontend/src/ipc/tauriMergeRequests.test.ts"
  ],
  "tests_added": [
    {
      "name": "mergeRequestBranchText.test.ts: the branch copy's words name the branch it copies, and what it copied",
      "proves": "copyBranchTitle → `Copy source branch name: <b>`, copiedBranchTitle → `Copied <b>` exactly (request rules 3, 4)"
    },
    {
      "name": "useBranchCopy.test.ts: a copy writes the bare branch, shows Copied for two seconds, then the copy words again",
      "proves": "writeText gets exactly the branch; state is copied until 1999 ms and back to ready at 2000 ms; no warning logged"
    },
    {
      "name": "useBranchCopy.test.ts: a second copy while Copied shows restarts the two seconds",
      "proves": "a second click restarts the timer instead of keeping the first deadline"
    },
    {
      "name": "useBranchCopy.test.ts: a refused clipboard shows Copy failed for two seconds and logs it",
      "proves": "failure state and COPY_FAILED_WORD for 2 s, then ready; logs mergeRequests.copy_branch_failed"
    },
    {
      "name": "useBranchCopy.test.ts: the words follow the row's branch, and stopping the scope clears the pending timer",
      "proves": "no timer while idle (kills immediate:true); the words follow a changed branch; stopping the scope leaves no timer"
    },
    {
      "name": "MergeRequestsPage.test.ts: each_row_has_a_branch_copy_row_control_after_its_meta_line_and_before_its_labels",
      "proves": "every row renders the button; on a labelled fork row it carries data-row-control, shrink-0, the tooltip and aria-label words, no error colour, and sits after the meta </p> and before the first label"
    },
    {
      "name": "fixtureMergeRequestData.test.ts: every row has its own bare source branch, a fork's too",
      "proves": "40 distinct names, given exact values (fork row 639 included)"
    }
  ],
  "smoke_evidence": [
    {
      "command": "pnpm -C frontend typecheck; lint; fmt:check; test; unused",
      "observed": "vue-tsc -b clean; oxlint + eslint clean; `All matched files use the correct format.`; `Test Files 321 passed (321) Tests 4920 passed (4920)`; knip clean"
    },
    {
      "command": "just app-session start-fixture --name cb --diff --mr list --open-mr --size 1280x800; hover 'Copy source branch name: 639-show-overdue-cards-in-red'",
      "observed": "Dark-theme screenshot: the copy icon sits right after `+24 −5 · 2 files` and before the `frontend` label, with the tooltip `Copy source branch name: 639-show-overdue-cards-in-red`. Columns are unchanged."
    },
    {
      "command": "app-session click 'Copy source branch name: 639-…' then read aria-label; wait 2.5 s; read again",
      "observed": "`Copied 639-show-overdue-cards-in-red` with class `shrink-0 cursor-pointer rounded p-1 hover:bg-hover`; the screenshot shows the check icon; after 2.5 s the label is back to `Copy source branch name: 639-show-overdue-cards-in-red`"
    },
    {
      "command": "app-session read: hook console.info; click copy on !638; then click 'Open !639 on GitLab: …' as a positive control",
      "observed": "After the copy click: `{\"lines\":[],\"label\":\"Copied 638-keep-the-board-s-scroll-position-on-reload\"}`, so no page opened. After the title click: `[info] mergeRequests.fixture_page {page: \".../merge_requests/639\"}`, so the hook does catch page opens."
    },
    {
      "command": "app-session read: wrap navigator.clipboard.writeText; click copy on fork row !631",
      "observed": "`{\"copied\":[\"631-let-a-card-belong-to-two-lists\"],\"pages\":1}`: the bare name was written; the page count is still 1 (only the control click)."
    },
    {
      "command": "light theme (data-theme=light): hover !637; make writeText reject, click !637; restore it, click !636",
      "observed": "Light screenshot shows the tooltip. Failure: `[\"Copy failed\",\"… text-problem-error\",\"rgb(229, 82, 48)\"]`, and the screenshot shows a red copy icon. After 2.5 s no button is in the copied or failed state. Success: `Copied 636-fix-the-week-view-on-sundays`."
    },
    {
      "command": "just app-session stop --name cb",
      "observed": "{\"stopped\":\"cb\",\"session\":\"ended\",… webdriver stopped, vite stopped}"
    }
  ],
  "mutation": {
    "command": "just mutants HEAD (TS only, no Rust): 229 killed, 166 survived, 4 no coverage. useBranchCopy.ts 92% (0 survived), mergeRequestBranchText.ts 100%",
    "survivors": [
      "frontend/src/ipc/fixtureMergeRequestData.ts:289 regex /[^a-z0-9]+/ → /[^a-z0-9]/ — equivalent: no fixture title has two separator characters in a row, so the names are identical",
      "frontend/src/ui/useBranchCopy.ts:44 exhaustive `never` default (2 NoCoverage) — equivalent: unreachable, the switch covers every BranchCopying value"
    ]
  },
  "acceptance_not_run": [],
  "deviations_from_brief": [
    "Words are in the new `ui/mergeRequestBranchText.ts` (+ test), not `mergeRequestsText.ts`: that file was at 299 lines and would have gone past max-lines 300. Main chose option (b); mergeRequestsText.ts is unchanged.",
    "Added `ui/useBranchCopy.ts` (+ test), approved by Main. Node vitest compiles SFCs for SSR, so a click cannot run in the node page test. The page test checks the markup; the click (copies, does not open the page) is shown in WebKit.",
    "`mergeRequestToasts.ts`: `SUCCESS_SHOWN_MS` is now exported (one word, approved by Main), so the button reuses the same constant.",
    "Docs keeper: tree.md needs rows for MergeRequestBranchCopy.vue, useBranchCopy.ts and mergeRequestBranchText.ts. `just map-check` passed here, but the files are still untracked.",
    "MergeRequestBranchCopy.vue is a new component, which VU15 asks to justify: it is the row's one control with its own state (the copy outcome and its timer), kept out of the already long MergeRequestRow.vue.",
    "A failed copy logs `mergeRequests.copy_branch_failed` (warn), as RangeFilesMenu does for its copy; the brief did not mention logging."
  ],
  "open_risks": [
    {
      "location": "frontend/src/ui/MergeRequestBranchCopy.vue:12",
      "risk": "The tooltip hides on click, so `Copied …` / `Copy failed` only shows on the next hover (aria-label updates at once). Whether the tooltip directive refreshes text while shown was not checked in WebKit."
    },
    {
      "location": "frontend/src/ui/MergeRequestsPage.test.ts:358",
      "risk": "The node page test cannot prove `@click.stop`. If the stop modifier were removed, only the WebKit smoke would catch it."
    }
  ]
}
