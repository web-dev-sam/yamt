# MrActivityWindowR1

Agent output (`agent://MrActivityWindowR1`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-31T21-12-25-171Z_01a2cdf2-6753-73bc-b30e-c504e70edacf/MrActivityWindowR1.md), collected 2027-01-01T00:10:38.569Z.

{
  "summary": "All nine findings are fixed. The dot's label now comes from `viewerPossessive`, which mergeRequests/index.ts now exports. The days field holds a plain number: `:value` plus `valueAsNumber`, no v-model. `pickRange` emits without its own Off check. The failure tooltip no longer ends in 'Refresh to try again.'. The contrast.ts doc and the ui/AGENTS.md sentence are reworded. On the 'Last [N] days' item, a digit or ArrowRight focuses the field with its text selected, and Enter applies.",
  "files_changed": [
    "frontend/src/ui/MergeRequestActivityMenu.vue",
    "frontend/src/ui/mergeRequestActivityText.ts",
    "frontend/src/ui/mergeRequestActivityText.test.ts",
    "frontend/src/mergeRequests/index.ts",
    "frontend/scripts/contrast.ts",
    "frontend/src/ui/AGENTS.md",
    ".omp/run/shots/mr-activity/menu-dark.png",
    ".omp/run/shots/mr-activity/menu-light.png",
    ".omp/run/shots/mr-activity/list-dark.png",
    ".omp/run/shots/mr-activity/list-light.png",
    ".omp/run/shots/mr-activity/box-dark.png",
    ".omp/run/shots/mr-activity/box-light.png",
    ".omp/run/shots/mr-activity/box-dark-scrolled.png",
    ".omp/run/shots/mr-activity/box-light-scrolled.png"
  ],
  "tests_added": [
    {
      "name": "words a_failed_row_is_named_with_why_and_ends_in_one_full_stop (updated)",
      "proves": "The failure text now ends at the reason itself: no doubled 'Refresh to try again.' after 'glab: Timeout.' or after '…worker stopped; try again.'"
    },
    {
      "name": "words the_dot_names_… (unchanged, still passes)",
      "proves": "activityDotLabel built on viewerPossessive still reads 'Your …' for Me and \"Anna Berg's …\" for a person"
    }
  ],
  "smoke_evidence": [
    {
      "command": "pnpm -C frontend typecheck; lint; fmt:check; test",
      "observed": "vue-tsc -b: no errors; oxlint + eslint: no output; oxfmt: 'All matched files use the correct format.' on 896 files; vitest: 'Test Files 326 passed (326)  Tests 5040 passed (5040)'"
    },
    {
      "command": "just app-session start-fixture --name actv --diff --mr list --open-mr --size 1280x800 (dark); focus the activity opener, then only keys: Enter, ArrowDown to Me, Enter, ArrowDown ×12",
      "observed": "Focus went Me → Anna Berg → … → 3 months → 'Last  days' (theme 'dark')"
    },
    {
      "command": "press 3 on the 'Last [N] days' item, then Enter; hover the opener",
      "observed": "activeElement 'INPUT value=3' (the selected 10 was replaced); opener aria-label and tooltip read 'Your activity, last 3 days' (screenshot /tmp/actv-tip.png)"
    },
    {
      "command": "reopen the menu with Enter; ArrowUp ×2 to 'Last  days'; ArrowRight; type 5; Enter",
      "observed": "after ArrowRight: 'INPUT 3', getSelection '3', focused; after 5 and Enter: 'Your activity, last 5 days'"
    },
    {
      "command": "click 'DVDmitri Volkov'; hover the opener",
      "observed": "tooltip: 'Activity of Dmitri Volkov, last 5 days. !640 was not read: glab failed: glab: Timeout on MergeRequest.iid.' No doubled advice, and the opener is in the error colour"
    },
    {
      "command": "Me, 1 week; shot menu, list, box, box-scrolled with data-theme dark, then light",
      "observed": "All 8 PNGs rewritten under .omp/run/shots/mr-activity/. Checked menu-light, list-dark and box-dark-scrolled: dots on 640, 639, 637, 635; the scrolled box ends at 'Labels: added ui; removed bug'"
    },
    {
      "command": "just app-session stop --name actv",
      "observed": "stopped webdriver and vite; folder removed"
    }
  ],
  "mutation": {
    "command": "just mutants HEAD: 225 web mutants in 3 files (mergeRequestActivityText.ts, contrast.ts, +1); 180 killed, 3 survived, 2 no coverage, score 97.30. No Rust changes. .vue is not mutated.",
    "survivors": [
      "None on changed lines. The 3 contrast.ts survivors (39:7 <=→<, 62:88 ''→literal, 67:32 >=→>) are on lines this round did not touch; only the doc comment at 56-57 changed.",
      "mergeRequestActivityText.ts:132 exhaustive default (NoCoverage): on an unchanged line; it is the never arm and cannot be reached"
    ]
  },
  "acceptance_not_run": [],
  "deviations_from_brief": [
    "frontend/src/mergeRequests/AGENTS.md:23 (not Owned) lists who reads viewerPossessive: turnText, reviewSortedText, reviewFailedText. It should also name activityDotLabel (ui/mergeRequestActivityText.ts) as a reader at `start`.",
    "ui/AGENTS.md: besides the 2724 rewording, the days item's sentence now also names the keyboard path (a digit or Arrow Right focuses the field with its text selected, Enter applies), so the guide matches 2725.",
    "The keyboard path has no node test. ui/ tests render through SSR, so they cannot send keydowns, and the handler lives in the .vue file. It is proven only by the WebKit smoke above."
  ],
  "open_risks": [
    {
      "location": "frontend/src/ui/MergeRequestActivityMenu.vue:239 (:value=\"typed\")",
      "risk": "When the field holds text that is not a number, valueAsNumber is NaN and Vue re-renders the value as 'NaN'. WebKit sanitizes that to '' and clears partial text such as '-' or '2.'. Both are invalid days anyway, but the clearing may surprise."
    },
    {
      "location": "frontend/src/ui/MergeRequestActivityMenu.vue:140 (digit → selectField)",
      "risk": "The typed digit lands in the field because WebKit sends keypress to the element that has focus after keydown (seen in the smoke). An engine that does not do this would drop the first digit."
    }
  ]
}
