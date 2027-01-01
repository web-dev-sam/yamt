# MrActivityWindowBoundary

Agent output (`agent://MrActivityWindowBoundary`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-31T21-12-25-171Z_01a2cdf2-6753-73bc-b30e-c504e70edacf/MrActivityWindowBoundary.md), collected 2026-12-31T23:56:51.801Z.

{
  "verdict": "fail",
  "checked": [
    "Ownership: all text files are under Owned. Deviations accepted: page test in MergeRequestsPage.test.ts (TS1149 case clash), activityName, failure wording, extra scrolled shots.",
    "Words in one file: the new .vue files and View/Row hunks have no literal words; all come from mergeRequestActivityText.ts or shared helpers. activityWords switch ends in never; no VU18 separators.",
    "Colour token: --color-activity is in style.css @theme and all 9 themes/*.css, each with a source comment. Dark yellows as is; light ones keep their hue, lowered to just over 3:1; Atom Light #cb7701 ≈3.25:1.",
    "contrast.ts rename: ansiContrastFindings, ANSI_TOKEN and PANEL_TOKEN have no code users left. ALLOWED_VALUES comes from MEASURED_TOKENS (one source). ContrastRule widens ThemeViolation. Stale tree.md/RK58 names: docs keeper.",
    "Boundaries: new files reach state only via useMergeRequests(), import no window root or lsp/ (PM10, PM3). View adds the third useHoverMenu kind via partOf/menu, shown when project.kind==='found'.",
    "Contract: menu props/emits/expose, item order, aria states, field keys; dot button, dialog box, header, 60vh list; entry icons per design §5, excerpt as text, page buttons; w-4 slot only while on. VU2 order matches."
  ],
  "findings": [
    {
      "file": "frontend/src/ui/mergeRequestActivityText.ts",
      "line": 68,
      "severity": "block",
      "rule_id": "principles-2",
      "problem": "activityDotLabel builds its own possessive ('Your' or `${person.name}'s`). mergeRequests/AGENTS.md:23 makes `viewerPossessive(viewer, at)` the only owner of a viewer's possessive, so this copies that rule into a second place where it can drift.",
      "fix": "Export viewerPossessive from mergeRequests/index.ts (deviation: the file is outside Owned) and return `${viewerPossessive(person, \"start\")} activity on this merge request`."
    },
    {
      "file": "frontend/src/ui/MergeRequestActivityMenu.vue",
      "line": 63,
      "severity": "should",
      "rule_id": "principles-1",
      "problem": "typed is a string ref, but v-model on <input type=\"number\"> makes Vue store a number. So typed.value lies about its type at runtime, and a later string method on it would throw. Nothing else depends on it yet.",
      "fix": "Drop v-model. Keep `typed` as a number, bind `:value`, and on @input read the field's `valueAsNumber` through a template ref (NaN gives daysRange null)."
    },
    {
      "file": "frontend/src/ui/MergeRequestActivityMenu.vue",
      "line": 113,
      "severity": "should",
      "problem": "pickRange re-checks Off, but the state's pickActivityRange already does nothing while Off (mergeRequestActivity.ts:157). If that rule changes in its owner, the menu would quietly keep the old one.",
      "fix": "Have pickRange emit `pickRange` without the guard; aria-disabled stays for the looks and the state stays the one place for the rule."
    },
    {
      "file": "frontend/src/ui/mergeRequestActivityText.ts",
      "line": 58,
      "severity": "should",
      "problem": "The fixed tail 'Refresh to try again.' follows reasons that already say what to do. Users see '…install glab, then Refresh. Refresh to try again.' and, pinned by its own test, '…worker stopped; try again. Refresh to try again.' This is design §5's string, so changing it is a product call.",
      "fix": "Ask the orchestrator to put this to the owner: drop the tail when `why` already names a next step (glabRefusalText and problemText both do)."
    },
    {
      "file": "frontend/scripts/contrast.ts",
      "line": 56,
      "severity": "nit",
      "rule_id": "R-open-1",
      "problem": "The doc comment repeats the 4.5:1 and 3:1 values that MINIMUMS already holds, so it goes stale when a ratio changes. Only the WCAG 1.4.11 source is new information; the cost of keeping it grows with each added rule.",
      "fix": "Shorten it to name the panel and the WCAG 1.4.11 source, and let MINIMUMS carry the numbers."
    },
    {
      "file": "frontend/src/ui/AGENTS.md",
      "line": 107,
      "severity": "nit",
      "problem": "'(absent while Off, so columns stay aligned)' puts the cause on the wrong clause. Columns stay aligned because every row has the slot while on. A reader may wrongly think the slot is optional per row.",
      "fix": "Reword to 'present on every row while on, so columns stay aligned, and absent while Off'."
    }
  ]
}
