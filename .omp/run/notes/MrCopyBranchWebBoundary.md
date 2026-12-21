# MrCopyBranchWebBoundary

Agent output (`agent://MrCopyBranchWebBoundary`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-21T08-34-25-773Z_01a297bc-d96d-757b-8965-8fe0f3ad2402/MrCopyBranchWebBoundary.md), collected 2026-12-21T09:05:00.178Z.

{
  "verdict": "pass",
  "checked": [
    "Ownership: all non-Owned files are granted deviations. The 3 new files lack tree.md rows, so map-check.sh fails at 3946533b; it is handed to the docs keeper and must land before the gate.",
    "Edges: the branch copy files import only tooltip, ipc log, copyOrSelect, the words file, the SUCCESS_SHOWN_MS constant and rangeText's COPY_FAILED_WORD. No window root, lsp/ or tauri, no cycle (PM2, PM5, PM8, PM10).",
    "Contract: the button is after the meta <p>, before the labels (Row.vue:152), with data-row-control, @click.stop, shrink-0 and the description button's classes; title is shared with aria-label; useTimeoutFn (VU12, VU13).",
    "Single sources: SUCCESS_SHOWN_MS and copyOrSelect are reused. RangeMessage and ServerMenu keep untimed copied flags, so useBranchCopy is not a second copy. The fixture slug regex appears only once.",
    "Growth: the row only gains a child. The new component has one job, with its VU15 reason given. `copying` is local UI state (like RangeFilesMenu's `failed`) and needs no state.md row. Every Generated.MergeRequestRow literal got sourceBranch.",
    "Accepted deviations: the words file (the 300-line cap), the composable (SSR tests), the SUCCESS_SHOWN_MS export and the warn log (like range.copy_unreviewed_failed). The AGENTS.md sentence is accurate; plan #211 is the orchestrator's (DR5)."
  ],
  "findings": [
    {
      "file": "frontend/src/ui/useBranchCopy.ts",
      "line": 1,
      "severity": "should",
      "rule_id": "PM10",
      "problem": "This file serves only the merge-request page, but its name is outside windowFence.ts SHARED_PAGE_FILE (MergeRequest|mergeRequest|CiStatus), so a later import of store.ts or lsp/ would pass fences.ts unnoticed. The row composables useRowLinks and useRowDiscussions live in mergeRequest*.ts files.",
      "fix": "Rename the file and its test to mergeRequestBranchCopy.ts / mergeRequestBranchCopy.test.ts, keeping the useBranchCopy export, so PM10's fence covers it."
    },
    {
      "file": "frontend/src/ui/useBranchCopy.ts",
      "line": 25,
      "severity": "should",
      "rule_id": "R-open-1",
      "problem": "The doc comment repeats what the names already say (useBranchCopy, title, copying, SUCCESS_SHOWN_MS), so deleting it loses nothing (CP2). Nothing gets harder as the app grows, except the comment drifting from the code.",
      "fix": "Delete the `/** … */` line; the export name and SUCCESS_SHOWN_MS already say it."
    },
    {
      "file": "frontend/src/ui/mergeRequestBranchText.ts",
      "line": 6,
      "severity": "nit",
      "problem": "`Copied ` is written out again, although the app already has the word as COPIED in serverText.ts, while the failure word is shared as COPY_FAILED_WORD. A change to the word would miss this place; nothing else gets harder.",
      "fix": "Build it as `${COPIED} ${branch}`, importing COPIED from serverText.ts."
    },
    {
      "file": "frontend/src/ui/useBranchCopy.ts",
      "line": 17,
      "severity": "nit",
      "problem": "The state `copying` (ready/copied/failed) reads as 'a copy in progress', but it holds the outcome being shown, so a reader of `copying === 'failed'` must open the type to see this. Nothing else gets harder.",
      "fix": "Rename `copying`/`BranchCopying` to `outcome`/`CopyOutcome` (values unchanged)."
    }
  ]
}
