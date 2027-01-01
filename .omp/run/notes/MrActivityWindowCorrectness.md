# MrActivityWindowCorrectness

Agent output (`agent://MrActivityWindowCorrectness`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-31T21-12-25-171Z_01a2cdf2-6753-73bc-b30e-c504e70edacf/MrActivityWindowCorrectness.md), collected 2026-12-31T23:57:19.397Z.

{
  "verdict": "fail",
  "checked": [
    "Slot: Row.vue first flex child is the w-4 slot, only while on. It holds the Dot only for a non-empty timeline; unread rows get an empty slot. Row is the only renderer. Test: one slot per row, slot before img, none while Off.",
    "Dot box: Links' useHoverBox wiring; click.stop. Focus opens, Escape closes and refocuses; entry buttons follow in the DOM. Static dot; 15 icons match design §5; plain-text excerpt (RK60); opens the discussion page.",
    "Days field: daysRange takes whole numbers 1-365, min=1, max=MAX_DAYS. Empty reads as 0, so aria-invalid and no emit. Enter applies once (.self stops a second apply); arrows, Home and End stay in the field; disabled while Off.",
    "Failure words: refused goes to glabRefusalText, failed to problemText step 'activity'. One full stop added. Words test pins every kind, both person forms, 1/10/365 days. Page test: error colour, tooltip, names !640.",
    "Colour in all 10 blocks; ratios recomputed: light themes 3.001-3.256, dark 8.1-16.0. Tests for RK86, 3:1 vs 4.5:1 and the alpha bad-value each fail if their rule is removed. contrastFindings has no other callers.",
    "Survivors: contrast.ts:67 and :39 are equivalent (brute force: no pair hits exactly 3 or 4.5; no channel at the knee). :62 and the never at :126 are (a). themes.ts survivors predate this slice. Deviations accepted."
  ],
  "findings": [
    {
      "file": "frontend/src/ui/MergeRequestActivityMenu.vue",
      "line": 221,
      "severity": "block",
      "problem": "The days field cannot be reached by keyboard. useDropdownMenu focuses and steps only through MENU_ITEMS, which skips the input. Tab closes the menu, and the focused 'Last [N] days' item ignores typed digits. A keyboard-only user can apply only the preset count and never enter another 1-365 value.",
      "fix": "On the days item's keydown, make a digit or ArrowRight focus the input and select its text. Add a keyboard path to the WebKit smoke: arrow to the item, type 3, Enter, and see 'last 3 days'."
    },
    {
      "file": "frontend/src/ui/mergeRequestActivityText.ts",
      "line": 58,
      "severity": "should",
      "problem": "The fixed suffix repeats advice the reason already gives: '…install glab, then Refresh. Refresh to try again.' and '…worker stopped; try again. Refresh to try again.' Each new refusal wording will double up the same way.",
      "fix": "Add 'Refresh to try again.' only for reasons that carry no advice, or drop it as reviewFailedText does, and update the two test strings."
    },
    {
      "file": "frontend/src/ui/MergeRequestActivityMenu.vue",
      "line": 63,
      "severity": "nit",
      "problem": "`typed` is declared Ref<string>, but v-model on type=number writes a number into it, so the type is wrong; only Number(...) hides it. Nothing gets harder as the app grows.",
      "fix": "Declare shallowRef<number | string>(FIRST_DAYS) so the type matches what v-model writes."
    }
  ]
}
