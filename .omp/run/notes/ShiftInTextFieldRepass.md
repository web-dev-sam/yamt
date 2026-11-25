# ShiftInTextFieldRepass

Agent output (`agent://ShiftInTextFieldRepass`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-11-24T17-57-44-527Z_01a20eb4-dfcf-7208-ac0d-c1fed1fa9dd9/ShiftInTextFieldRepass.md), collected 2026-11-25T13:10:46.277Z.

{
  "gate": "pass",
  "failures": [],
  "smoke": [
    {
      "recipe": "just check (re-pass, once)",
      "observed": "exit=0 after 49.67 s. nextest printed `Summary [14.468s] 1588 tests run: 1588 passed, 65 skipped`, then `map-check: ok`. hooks-test ended `ℹ fail 0 … duration_ms 234.5`. Log: /tmp/sf2-check.log",
      "pass": true
    },
    {
      "recipe": "1a dark: review/seeded/linedUp, tree view, board.ts, reply box (thread count) + new box (right gutter line 7), typing in new box, raw keyDown \\uE008",
      "observed": "theme=dark. Before Shift: active=TEXTAREA(Write a comment…), Reply… => Post,Queue ; Write a comment… => Queue ; sums hidden in data, docs, src, api, board, tools and vendor ('public' has no sums). Shift held: Write a comment… => Send ; Reply… => Post,Queue ; all sums still hidden. Released: Queue/Queue. Screenshot: /tmp/vf2-field-dark.png",
      "pass": true
    },
    {
      "recipe": "1b dark: real WebDriver click on .cm-line containing MAX_ACTIVITY (right editor), hold Shift",
      "observed": "Focused element: DIV.cm-content, ce=true, aria-readonly=true, hasFocus=true. Before Shift: both boxes Queue, sums hidden. Shift held: Reply… => Post,Send ; Write a comment… => Send ; sums visible in data, docs, src, api, board, tools and vendor. Released: both Queue, sums hidden. Screenshot: /tmp/vf2-nofield-dark.png",
      "pass": true
    },
    {
      "recipe": "1a light (Settings → Light → Back; re-clicked the new box and typed '!')",
      "observed": "theme=light. Shift held: active=TEXTAREA(Write a comment…), Write a comment… => Send ; Reply… => Post,Queue ; all sums hidden. Released: Queue/Queue. Screenshot: /tmp/vf2-field-light.png",
      "pass": true
    },
    {
      "recipe": "1b light: real click on .cm-line containing MAX_ACTIVITY, hold Shift",
      "observed": "Focused element: DIV.cm-content, ce=true, aria-readonly=true, hasFocus=true. Shift held: Reply… => Post,Send ; Write a comment… => Send ; all sums visible. Released: Queue/Queue, sums hidden. Screenshot: /tmp/vf2-nofield-light.png. Session sf stopped (webdriver and vite stopped, folder removed).",
      "pass": true
    }
  ],
  "environment": "main 72ac9c41, clean tree. rustc 1.99.0, node v26.13.1, pnpm 12.0.0. Fixture ran through just app-session (WebKitWebDriver + MiniBrowser, private display). Shift held with raw W3C keyDown/keyUp \\uE008 on the driver port. No mutation run."
}
