# ShiftInTextFieldWebR1

Agent output (`agent://ShiftInTextFieldWebR1`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-11-24T17-57-44-527Z_01a20eb4-dfcf-7208-ac0d-c1fed1fa9dd9/ShiftInTextFieldWebR1.md), collected 2026-11-25T13:07:52.273Z.

{
  "summary": "`isTextField` (useShiftHeld.ts) now counts only fields the user can type into. A text area or text-like input that is `readOnly` is not one. Neither is an editable element marked `aria-readonly=\"true\"`, which is CodeMirror's read-only diff content. So clicking the diff and holding Shift shows Send in every box and every folder's sums again. Two unit tests cover this, and the rule-1 sentence in ui/AGENTS.md now describes the new rule.",
  "files_changed": [
    "frontend/src/ui/useShiftHeld.ts",
    "frontend/src/ui/useShiftHeld.test.ts",
    "frontend/src/ui/AGENTS.md"
  ],
  "tests_added": [
    {
      "name": "a readOnly text area or input and an editable element marked aria-readonly are no text fields",
      "proves": "readOnly TEXTAREA/INPUT and contenteditable with aria-readonly=\"true\" are not text fields; aria-readonly=\"false\" still is"
    },
    {
      "name": "Shift shows everywhere while a read-only editor has focus",
      "proves": "with a read-only editable element focused, held Shift is true for the window (no within) and inside a box"
    }
  ],
  "smoke_evidence": [
    {
      "command": "pnpm -C frontend typecheck; lint (exit 0); fmt:check; test",
      "observed": "vue-tsc -b clean; lint=0; fmt: All matched files use the correct format; Test Files 316 passed (316), Tests 4816 passed (4816)"
    },
    {
      "command": "just app-session start-fixture --name sf --range-case review --threads seeded --gitlab linedUp; click View as tree; click board.ts treeitem; click a line number (new comment box); real click '.cm-line' --nth 3",
      "observed": "active element: DIV.cm-content contenteditable=true aria-readonly=true"
    },
    {
      "command": "WebDriver POST /session/<id>/actions key keyDown \\uE008 (diff focused), read state, keyUp",
      "observed": "before: Write a comment… => Queue | data/docs/src/api/board/tools/vendor:hidden. held: active=DIV.cm-content ro=true | Write a comment… => Send | data/docs/src/api/board/tools/vendor:visible. released: Queue, all hidden"
    },
    {
      "command": "app-session click 'textarea'; WebDriver keyDown \\uE008, read, keyUp",
      "observed": "held: active=TEXTAREA | Write a comment… => Send | data/docs/src/api/board/tools/vendor:hidden. released: Queue, sums hidden"
    }
  ],
  "mutation": {
    "command": "just mutants HEAD → useShiftHeld.ts 110 killed, 0 survived, 0 no cov, score 100.00",
    "survivors": []
  },
  "acceptance_not_run": [],
  "deviations_from_brief": [
    "To hold Shift without releasing it I sent WebDriver /actions keyDown/keyUp with curl to the session's driver port. `app-session press` always presses and releases."
  ],
  "open_risks": [
    {
      "location": "frontend/src/ui/useShiftHeld.ts:72",
      "risk": "Only the exact attribute value \"true\" counts as read-only. That matches what CodeMirror writes, but an element with plain contenteditable whose author forgot aria-readonly still counts as a text field."
    }
  ]
}
