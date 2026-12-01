# DiffPaneSplitWeb

Agent output (`agent://DiffPaneSplitWeb`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-01T07-51-30-946Z_01a23096-5f82-777d-b3d9-1a6f4940bb94/DiffPaneSplitWeb.md), collected 2026-12-01T08:06:09.876Z.

{
  "summary": "You can now drag the divider between the left and right columns in the compare and range windows, the same way as the merge window's dividers. A double-click gives equal columns, and the split is saved as one shared value under `yamt.panes.diff`. The merge window's dividers work as before. All the lint, test and unused-code checks pass, and I ran each acceptance step in WebKit at 1280x800.",
  "files_changed": [
    "frontend/src/ui/paneSplit.ts",
    "frontend/src/ui/paneSplit.test.ts",
    "frontend/src/ui/usePaneDividers.ts",
    "frontend/src/ui/usePaneDividers.test.ts",
    "frontend/src/ui/PaneDivider.vue",
    "frontend/src/ui/MergeView.vue",
    "frontend/src/ui/ChoiceView.vue",
    "frontend/src/ui/CompareView.vue",
    "frontend/src/ui/RangeView.vue",
    "frontend/src/ui/compareStore.ts",
    "frontend/src/ui/rangeStore.ts",
    "frontend/src/ui/AGENTS.md"
  ],
  "tests_added": [
    {
      "name": "paneSplit: the diff grid has two columns from the split around the 2.5rem strip, each at least 220 px",
      "proves": "diffColumns builds minmax(min(220px, calc((100% - 2.5rem) / 2)), share×100fr) 2.5rem minmax(…, (1−share)×100fr)"
    },
    {
      "name": "paneSplit: diff columns start equal; a missing key writes nothing / a stored diff split is read back, its edges included",
      "proves": "the default is left 0.5 and nothing is written for it; stored 0.3, 0.01 and 0.99 are read back"
    },
    {
      "name": "paneSplit: a stored diff value that is %s gives equal columns without a warning (15 cases)",
      "proves": "anything that is not a number between 0.01 and 0.99 (strings, null, 0, 0.009, 0.991, 1, negative, Infinity, the merge split's shape) gives equal columns"
    },
    {
      "name": "paneSplit: a set diff split is written under its own key… / a diff storage that throws…",
      "proves": "stored under yamt.panes.diff and read by a second start, the merge key untouched; reset gives equal; a throwing storage warns panes.storage_failed and still keeps the value in memory"
    },
    {
      "name": "paneSplit: diff drag by dx from asymmetric widths / stops at 220 px for either column / narrower than two minimums keeps equal",
      "proves": "draggedDiff keeps the grab point and the sum, holds both 220 px limits (±1 px around each edge), and gives 0.5 for any dx when the sum is under 440 px"
    },
    {
      "name": "usePaneDividers: the diff divider accepts the same presses as a pane divider / a diff press measures once… / a diff press that cannot measure gives no drag",
      "proves": "one accepts rule and one press/reset shape for the diff handle, built from the same function as the merge handles"
    },
    {
      "name": "usePaneDividers: the diff divider's listeners drag by the hosts' widths and start nothing without hosts",
      "proves": "with either column host missing (sentence state) a press captures nothing and sets nothing; with both, a move of 100 gives left 0.4"
    }
  ],
  "smoke_evidence": [
    {
      "command": "pnpm -C frontend typecheck; lint; fmt:check; test; just web-unused",
      "observed": "vue-tsc -b clean; lint exit 0; 'All matched files use the correct format.'; 'Test Files 316 passed (316) Tests 4842 passed (4842)'; knip --include exports,types exit 0"
    },
    {
      "command": "app-session start-fixture --diff-case words --size 1280x800; read the columns; drag 'Left and Right widths' --dx 150",
      "observed": "before: left [254,488.5] strip [742.5,40] right [782.5,488.5]; after: left [254,638.5] strip [892.5,40] right [932.5,338.5], stored {\"left\":0.6535…}"
    },
    {
      "command": "drag 'div.col-start-2.row-start-2.cursor-col-resize' --dx -100 (the bare strip)",
      "observed": "left 538.5, strip [792.5,40], right 438.484"
    },
    {
      "command": "drag the header --dx 600, then --dx -1200; click --double; drag -150; location.reload()",
      "observed": "far right: right column 220 (cols '756.984375px 40px 220px'); far left: left column 220; double-click: 488.5/40/488.5, stored {\"left\":0.5}; after the reload the split is the same, 338.5/40/638.5"
    },
    {
      "command": "shot before and on hover of the divider, data-theme dark and light; cropped /tmp/dps/compare-*-crop.png",
      "observed": "three vertical dots in the header cell between Left and Right, visible in both dark and light"
    },
    {
      "command": "start-fixture --range-case review --threads seeded; read on 'config' (a sentence file); drag the header cell +150",
      "observed": "no 'Left and Right widths' separator is shown; localStorage yamt.panes.diff stays null (no drag)"
    },
    {
      "command": "range: open src/board/board.ts, open a thread at line 6, drag 'Left and Right widths' +150",
      "observed": "editors [254,488.5],[782.5,488.5] became [254,638.5],[932.5,338.5]; left thread host [300.4,442.6] became [300.4,592.6]; right thread row 828.9 became 978.9 (width 292.6); no text selected"
    },
    {
      "command": "range: drag the strip -50; switch to src/board/reminders.ts",
      "observed": "strip drag: 588.5/40/388.5; the new file shows the same 588.5/40/388.5"
    },
    {
      "command": "same session: location → /?diff (compare), then double-click, then back to ?range=review&threads=seeded",
      "observed": "compare shows 588.5/40/388.5 from the range page's value; after the reset there, range reminders.ts shows 488.5/40/488.5, stored {\"left\":0.5}"
    },
    {
      "command": "start-fixture (merge, default); drag 'Local and Result widths' +60, 'Result and Remote widths' -40, double-click remote, drag the left strip +50",
      "observed": "312.33×3 became 372.33/252.33/312.33; then Result stopped at 220 with Remote 344.66; double-click gave thirds back 312.33×3; strip drag gave 362.33/262.33/312.33"
    }
  ],
  "mutation": {
    "command": "just mutants HEAD (second run, after the extra test): 455 killed, 24 survived, 5 errors; paneSplit.ts 90.51 %, usePaneDividers.ts 97.78 %, compareStore.ts 98.71 %, rangeStore.ts 95.04 %",
    "survivors": [
      "paneSplit.ts:29,30,31,38,40,41 module-level constants (keys, WARN_EVENT, GUTTER_WIDTH, EQUAL_*) — gate-covered: not re-run under the vitest runner (#732); paneSplit.test.ts asserts each value",
      "paneSplit.ts:68, 94, 95 (dragged, readSplit) and usePaneDividers.ts:96 dividerHandle(\"\") — not changed lines, only moved; the code is the same as at fd73382e. The \"\" mutation does not type-check (it is not a Side)",
      "compareStore.ts:105, 257 and rangeStore.ts:122, 138, 141, 144, 157, 259 — not changed lines; the code is the same as before"
    ]
  },
  "acceptance_not_run": [],
  "deviations_from_brief": [
    "compareStore.ts and rangeStore.ts were at the 300-line max-lines limit. To make room I merged their duplicate `./settings` imports (value and type) into one line, and put `DiffSplitState` after the object type (`} & DiffSplitState;`). Both files are now exactly 300 lines.",
    "PaneDivider.vue: I renamed the prop `side: Side` to `boundary: Side | \"columns\"` (label table: local, remote, columns). MergeView and ChoiceView only pass `boundary=` instead of `side=`.",
    "RangeView: a file shown as a sentence keeps the old plain header cell (`v-else`), so no dots and no drag appear. When the columns are shown the cell is the divider. Even if a press did reach the handle, measuring would find no hosts and start nothing.",
    "Measuring the two columns lives once in usePaneDividers.ts (`useDiffDivider({ left, right }, split)` reads the template refs) instead of a copied width function in each view.",
    "Docs outside ui/AGENTS.md, for the docs keeper: project-map state.md needs a row for `diffSplit` (owner: compareStore and rangeStore through `createDiffSplit`; writers: `setDiffSplit` / `resetDiffSplit` from CompareView and RangeView, key yamt.panes.diff); tree.md wording for paneSplit.ts, usePaneDividers.ts and PaneDivider.vue (now four views).",
    "The 'drag far' step used --dx ±600/±1200. A --dx 900 drag ends outside the 1280 px viewport, so the app-session drag exits with an error even though the split had already stopped at 220 px."
  ],
  "open_risks": [
    {
      "location": "frontend/src/ui/paneSplit.ts:80-85 draggedDiff",
      "risk": "In a window narrower than two 220 px minimums, a press without a move saves 0.5 over the saved share (the merge window's `dragged` does the same). A zero-width measure would give NaN; that cannot happen today because a hidden view cannot be pressed."
    },
    {
      "location": "frontend/src/ui/RangeView.vue:194 (sentence-state header cell)",
      "risk": "Dragging across the plain cell still selects heading text (it did before this change). There is no resize there by design."
    }
  ]
}
