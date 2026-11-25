# ShiftInTextFieldCorrectness

Agent output (`agent://ShiftInTextFieldCorrectness`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-11-24T17-57-44-527Z_01a20eb4-dfcf-7208-ac0d-c1fed1fa9dd9/ShiftInTextFieldCorrectness.md), collected 2026-11-25T12:55:22.140Z.

{
  "verdict": "pass",
  "checked": [
    "Post box: RangeMessage:33 passes its li and the Post textarea renders inside it (no Teleport), so it shows Send. The reply box passes only its own textarea (RangeThreadBox:38), so Post typing leaves it Queue.",
    "Filter: the menu and its narrowBox render inside root (no Teleport), so the hint stays on there. The MR search input is outside root, so the hint goes off while typing in it.",
    "Listeners: one shared useActiveElement. It reads focus at start and goes away with the last consumer. The test checks focus/keydown listener count = 1 and that none remain after the last scope stops.",
    "isConnected risk accepted: with Shift up, `&&` skips the focus read, so each new press re-reads it. The only stale case is the rest of one hold after a Shift+click Send removes the box: nothing flashes, and it clears on release.",
    "Mutation survivors file is empty (94/94 killed), so no VF7 reasons needed checking. The tests' nested field, the null within, a focused button, the removed field and moving focus during a hold each kill a plausible bug. No tests run.",
    "Deviations accepted: textarea as within; isTypingTarget+isContentEditable; disconnected = no focus; one computed per consumer. Every consumer is wired; AGENTS.md L21/23/67 match the code."
  ],
  "findings": [
    {
      "file": "frontend/src/ui/RangeThreadBox.vue",
      "line": 38,
      "severity": "should",
      "problem": "Typing in an AI answer's Post box has no evidence: no test, and no smoke step covers it, even though it is rule 3 and the only reason for the textarea-not-section deviation. If a later refactor passes the box's section as `within`, the reply box will read Send while the user types in the Post box, and nothing will fail.",
      "fix": "Add a WebKit fixture step: open an AI answer's Post box, type, hold Shift. Record that Post reads Send, the reply box reads Queue and the folder sums stay hidden."
    }
  ]
}
