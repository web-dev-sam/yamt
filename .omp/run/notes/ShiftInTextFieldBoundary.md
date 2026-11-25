# ShiftInTextFieldBoundary

Agent output (`agent://ShiftInTextFieldBoundary`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-11-24T17-57-44-527Z_01a20eb4-dfcf-7208-ac0d-c1fed1fa9dd9/ShiftInTextFieldBoundary.md), collected 2026-11-25T12:54:31.136Z.

{
  "verdict": "pass",
  "checked": [
    "Only Owned files changed. `useShiftHeld(within?)` and `isTextField(Element|null)` match the contract; RangeApp.vue:66 calls it with no `within`.",
    "Deviations accepted: thread box passes its textarea (RangeThreadBox.vue:38); isTextField reuses isTypingTarget; removed field counts as no focus (useShiftHeld.ts:69); state and focus source shared, one computed per consumer.",
    "Scopes hold their fields: the filter root holds MergeRequestMenu's narrowBox and the `<li>` holds RangeMessageEditor's textarea, neither teleported. Only a note gets Edit and only an AI answer gets Post.",
    "New edges: useShiftHeld.ts imports typingTarget.ts (ui to ui, no cycle) and vueuse useActiveElement. No PM2/PM7/PM9/PM10 break. Rule 5 kept: Queue and Post still read the click's own shiftKey.",
    "ui/AGENTS.md:21,23,67 match the code and plan #202; #202's rejected 'a listener per component' is respected (one keydown and one focus listener per window, checked by a test).",
    "Comments: the doc lines on isTextField and useShiftHeld say what each is (CP2). The `in` check matches isTypingTarget's style, with no `as` or `!`."
  ],
  "findings": [
    {
      "file": ".omp/skills/project-map/state.md",
      "line": 80,
      "severity": "should",
      "rule_id": "PM6",
      "problem": "The Shift row still says one shared `useShiftHeld()`, and no row owns the new window focus source (`useFocused`). tree.md:292 and :310 omit `isTextField` and the `within` scope. The deviations hand the docs keeper only plan #202, so these rows drift and a reader finds no owner for the focused element.",
      "fix": "Docs keeper: in state.md:80 add the shared useActiveElement focus source and the per-consumer useShiftHeld(within) computed; in tree.md:292 and :310 name isTextField and the within scope."
    }
  ]
}
