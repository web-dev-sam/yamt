# MrActivityWindowR1Correctness

Agent output (`agent://MrActivityWindowR1Correctness`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-31T21-12-25-171Z_01a2cdf2-6753-73bc-b30e-c504e70edacf/MrActivityWindowR1Correctness.md), collected 2027-01-01T00:13:19.479Z.

{
  "verdict": "pass",
  "checked": [
    "#2725 fixed: daysItemKey (vue:131) handles Enter→pickDays, ArrowRight (preventDefault)/digit→focus+select field. useDropdownMenu.menuKey ignores both keys, no typeahead. WebKit smoke typed 3 and 5 by key and got 'last 3 days'/'last 5 days'.",
    "Keyboard path intact: target!==currentTarget guard stops field keys re-selecting or double-emitting through the item; Enter in field emits once; Off → disabled field, focus() no-op; Esc/Tab still close via menuKey; @click.stop kept.",
    "NaN: valueAsNumber NaN → daysRange null (Number.isInteger), aria-invalid, no emit. :value='NaN' clears only partial text no valid 1–365 entry passes through ('-', '2.', '1e'). Reopen resets via watch. Open risk accepted, under block bar.",
    "#2727 fixed another way (#2720's fix): typed is shallowRef<number>, :value + valueAsNumber on @input, no v-model, so the type is honest. #2721: guard gone; pickActivityRange no-ops while Off (mergeRequestActivity.ts:158).",
    "#2726 fixed: tail dropped; test exact strings (test.ts:85,92) fail if it returns. Dot label on viewerPossessive is pinned for Me and person (test.ts:112-113). For the docs keeper: design.md:457, mergeRequests/AGENTS.md:23 stale.",
    "Survivors: text.ts:132 never arm is (a) valid. The contrast.ts 39/62/67 ones are unchanged from MrActivityWindow's reviewed list (only doc lines 56-57 changed). .vue is not mutated, so the keyboard path rests on the smoke. Ran no tests."
  ],
  "findings": []
}
