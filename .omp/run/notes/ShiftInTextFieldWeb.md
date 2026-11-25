# ShiftInTextFieldWeb

Agent output (`agent://ShiftInTextFieldWeb`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-11-24T17-57-44-527Z_01a20eb4-dfcf-7208-ac0d-c1fed1fa9dd9/ShiftInTextFieldWeb.md), collected 2026-11-25T12:52:51.739Z.

{
  "summary": "Shift in a focused text field now changes only its own box. `useShiftHeld(within?)` shows Shift while held when no text field has focus, the focused field has left the page, or the field is inside `within`. Focus comes from one shared vueuse `useActiveElement` per window. `isTextField` = `isTypingTarget` + `isContentEditable`. Wired: RangeApp (no `within`), thread box (its textarea), RangeMessage (its li), MergeRequestFilter (its root). `ui/AGENTS.md` updated.",
  "files_changed": [
    "frontend/src/ui/useShiftHeld.ts",
    "frontend/src/ui/useShiftHeld.test.ts",
    "frontend/src/ui/RangeThreadBox.vue",
    "frontend/src/ui/RangeMessage.vue",
    "frontend/src/ui/MergeRequestFilter.vue",
    "frontend/src/ui/AGENTS.md"
  ],
  "tests_added": [
    {
      "name": "a text area, a text-like input and an editable element are text fields",
      "proves": "Rule 1, positive cases: textarea, text/search input, contentEditable element"
    },
    {
      "name": "a %s input is no text field (checkbox, radio, button, range, color)",
      "proves": "Rule 1: the non-text inputs listed in the request are not text fields"
    },
    {
      "name": "a button, a plain element and nothing are no text fields",
      "proves": "non-text focus targets and null are not text fields"
    },
    {
      "name": "with no text field focused, Shift shows in the window and in every box",
      "proves": "rule 4: no focus, a focused button inside a box, or a focused plain element: the window-wide and the box consumers both show Shift"
    },
    {
      "name": "with a text field focused, Shift shows only in the box that holds it",
      "proves": "rules 2–3: only the box holding the field shows Shift (field nested deeper); the window-wide consumer, another box and an unmounted box (within null) stay off"
    },
    {
      "name": "moving focus while Shift is held moves where it shows at once",
      "proves": "a focus event alone changes the result while Shift is held: field → none → an editable element outside the box"
    },
    {
      "name": "a focused text field taken out of the page no longer holds Shift back",
      "proves": "a focused field that has left the page (isConnected false) counts as no focus"
    },
    {
      "name": "every box shares one state, one focus source and one set of listeners until the last one goes",
      "proves": "two consumers add one keydown and one focus listener on window; every listener is removed when the last consumer goes (replaces the old shared-identity test)"
    }
  ],
  "smoke_evidence": [
    {
      "command": "pnpm -C frontend typecheck; lint; fmt:check; test; sfc-order",
      "observed": "vue-tsc -b: no output. lint: exit 0. oxfmt: \"All matched files use the correct format. Finished … on 869 files\". test: \"Test Files 316 passed (316) Tests 4814 passed (4814)\". sfc-order: no output."
    },
    {
      "command": "just web-unused; just sfc-order; just arch-check",
      "observed": "knip --include exports,types: exit 0, no findings. check-sfc-order: no output. \"arch-check: ok\""
    },
    {
      "command": "just app-session start-fixture --name sf --range-case review --threads seeded --gitlab linedUp; tree view; src/board/board.ts; reply box on board.ts:6 (typed \"a reply\"); new comment box board.ts:25 (typed \"new comment\", focused); WebDriver POST /actions keyDown \\uE008",
      "observed": "focus TEXTAREA \"Write a comment…\"; boxes [[board.ts:6,\"Queue\"],[board.ts:25,\"Send\"]]; folders data/docs/src/api/board/tools/vendor all \"=hidden\". After keyUp: both Queue, all hidden."
    },
    {
      "command": "same session: app-session click .cm-line --nth 30 (diff text), then keyDown \\uE008",
      "observed": "focus DIV.cm-scroller editable=false; boxes [[board.ts:6,\"Send\"],[board.ts:25,\"Send\"]]; folders data+1−0, docs+4−1, src+55−64, api+0−43, board+55−21, tools+2−0, vendor+1−1 all \"=visible\". keyUp: both Queue, all hidden."
    },
    {
      "command": "same session, Shift held throughout: JS .focus() on the reply textarea, then blur()",
      "observed": "reply focused: [board.ts:6 \"Send\", board.ts:25 \"Queue\"], folders hidden. After blur (BODY): both Send, folders visible. Each focus change took effect while Shift stayed held."
    },
    {
      "command": "app-session shot (WebDriver page), Shift held, dark + light themes",
      "observed": "/tmp/sf-held-field-dark.png, /tmp/sf-held-field-light.png: new box reads Send, reply box Queue, folder sums hidden. /tmp/sf-held-nofield-dark.png, /tmp/sf-held-nofield-light.png: both boxes Send, folder +a −r shown."
    },
    {
      "command": "just app-session start-fixture --name sfm --diff --mr list --open-mr; click Label; keyDown \\uE008 with focus on menu item, then in \"Search merge requests\", then on body",
      "observed": "focus BUTTON: minus 6 of 6 rows. Focus INPUT \"Search merge requests\": minus 0 (hint off). Focus BODY: minus 6. Shots /tmp/sfm-search-dark.png, /tmp/sfm-nofield-dark.png."
    }
  ],
  "mutation": {
    "command": "just mutants HEAD → useShiftHeld.ts: 94 killed, 0 timeout, 0 survived, 0 no-cov, score 100.00",
    "survivors": []
  },
  "acceptance_not_run": [],
  "deviations_from_brief": [
    "RangeThreadBox passes its textarea (`field`), not its root `<section>`, as `within`. The section also holds its messages' Post boxes, so typing in an AI answer's Post box would have turned the thread's reply Queue into Send (rule 2).",
    "`isTextField` reuses `typingTarget.ts` `isTypingTarget` (already shared by CiStatusBox, MergeRequestDiscussions and MergeRequestPersonView) and adds `isContentEditable`. So 'text-like input' means its allowlist: text, search, url, email, password, tel, number. Rule 1's checkbox, radio, button, range and colour are excluded, and so are date/time/file inputs.",
    "My own decision: a focused text field that is no longer in the page (`isConnected` false) counts as no focus. Without this, a field removed while focused (for example a draft dropped by Ctrl+Enter) could keep every Shift effect hidden until focus moved. I chose this over vueuse's `triggerOnRemoval`, which keeps a whole-document subtree MutationObserver running at all times.",
    "`useShiftHeld` is no longer wrapped in `createSharedComposable`. The key state (`useShiftState`) and the focus source (`useFocused`) are shared, and each consumer gets its own cheap `computed`. The old test that checked two calls return the same ref became a listener-count test.",
    "In `ui/AGENTS.md` I added a new paragraph \"Shift in a focused text field\" after Queue and Note, changed Queue and Note's `useShiftHeld()` to `useShiftHeld(within)`, and changed the filter sentence to `useShiftHeld(root)`. Nothing outside `ui/AGENTS.md` was edited; plan §2 #202 is the docs keeper's."
  ],
  "open_risks": [
    {
      "location": "frontend/src/ui/useShiftHeld.ts:68-73",
      "risk": "The `isConnected` check runs only when the computed re-runs (a Shift press or a focus event). If a focused field is removed while Shift is already held, other boxes stay Queue until the next Shift press or focus change."
    },
    {
      "location": "frontend/src/ui/useShiftHeld.ts:61-66",
      "risk": "Any contentEditable counts as a text field. The range diff is read-only (seen in WebKit: cm-scroller focused, editable=false), but a future editable CodeMirror view in a window with Shift consumers would hide the folder sums while it has focus."
    },
    {
      "location": "frontend/src/ui/MergeRequestFilter.vue:57",
      "risk": "The own-box case (typing in the filter's narrowing box, which holds Shift's hint on) is covered only by the unit rule. The fixture's Label menu had 6 choices, below `NARROW_FROM`, so it showed no narrowing box in WebKit."
    }
  ]
}
