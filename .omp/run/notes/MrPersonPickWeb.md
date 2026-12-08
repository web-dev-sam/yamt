# MrPersonPickWeb

Agent output (`agent://MrPersonPickWeb`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-08T10-48-16-838Z_01a25544-b8c6-745e-8a78-20f31eda65ef/MrPersonPickWeb.md), collected 2026-12-08T11:15:37.734Z.

{
  "summary": "No code change: I found no defect at base. A pick in \"Whose discussions\" re-sorts the entries and updates the count line, the picker and the turn words everywhere I tried it. Main's hypothesis explains what the owner saw: at base, review mode also set Reviewer = X and Draft = ready, so the view lists only X's ready rows. Someone who takes little part in those discussions gets the same order as X, except the few entries X took part in, and the same turn words. Part A removes those filters.",
  "files_changed": [],
  "tests_added": [],
  "smoke_evidence": [
    {
      "command": "just app-session start-fixture --name pp --diff --mr list --open-mr --size 1280x800; click Discussions, open the picker, pick Anna Berg / Me / Ben Okafor",
      "observed": "\"15 of 56 wait for you || SWMe\" -> \"13 of 56 wait for Anna Berg || ABAnna Berg\" with entries re-sorted (!636 Anna first) -> Me \"15 of 56 wait for you\" -> \"11 of 56 wait for Ben Okafor\". Keyboard pick (ArrowDown, Enter), hover-opened pick, an expanded entry, ?mr=many and a production vite build all updated too. Screenshots /tmp/pp-before.png, /tmp/pp-after.png."
    },
    {
      "command": "Fixture with review mode on Dmitri Volkov, then Discussions, then picks Me / Anna / Chiara (the 9 discussions on his ready rows)",
      "observed": "Dmitri: \"1 of 9 waits for Dmitri Volkov | 22:Dmitri Volkov's turn, 63800, 17, 18, 19, 63900, 63801, 61401, 61400\"; Me: \"1 of 9 waits for you | 18:Your turn, 63801:Open, 63800, 17, ...\"; Anna: \"2 of 9 wait for Anna Berg | 17:Anna Berg's turn, 22:Anna Berg's turn, 19, 18, 63900 ...\"."
    },
    {
      "command": "Real app: the main checkout's target/debug/yamt (built 2026-12-07) against this tree's frontend on vite --mode tauri port 5173; start-app --range main...feature --glab mr-review-mode --mr",
      "observed": "Discussions \"1 of 8 waits for you || SDMe\" -> pick Anna: \"0 of 8 wait for Anna Berg || ABAnna Berg\", entries re-sorted (!97 Anna first, turn words \"Ben Okafor's turn\"). Review mode Ben, then picks Anna and Me: picker name changed each time."
    },
    {
      "command": "Throwaway probe (written, run, then removed; tree clean): personEntries over Dmitri's ready rows 639,638,629,624,622,614,609 for dmitri / a non-participant / anna",
      "observed": "dmitri: 22/turn 63800/started 17/wrote 18 19 63900 63801 61401 61400 (reviewer). Non-participant: 17 18 19 22 63900 63801 63800 61401 61400 (all other). The same order, with only the 3 entries Dmitri took part in moved. Turn kinds the same except 22. anna: 17 and 22 first, the rest unchanged."
    }
  ],
  "mutation": {
    "command": "not run: no files changed, so nothing to mutate",
    "survivors": []
  },
  "acceptance_not_run": [
    "Failing-first test: none written. The defect does not reproduce at base in the page test, the WebKit fixture or the real Linux app, so a failing test would be invented. Main's instruction (3): no code change.",
    "pnpm typecheck/lint/fmt:check/test and just mutants HEAD: not run because no file changed.",
    "Light-theme screenshots and macOS WKWebView: not taken. Nothing changed to show, and macOS cannot run here; the code reasoning is in open_risks."
  ],
  "deviations_from_brief": [
    "Ended with no code change on Main's instruction (3): the reproduction explains the report and the code review found no defect.",
    "Ran the real app from the main checkout's existing target/debug/yamt (a dev-URL build) against this tree's frontend on vite --mode tauri port 5173, instead of building this tree's debug app."
  ],
  "open_risks": [
    {
      "location": "frontend/src/ui/mergeRequestPersonView.ts:209-243",
      "risk": "[INFERENCE] No defect found. pickPerson raises `order`, so orderedOf sorts afresh; keptInPlace runs only within one order. The picker's click and key paths (useHoverMenu, useDropdownMenu, MergeRequestMenu) have no navigator.platform branch."
    },
    {
      "location": "frontend/src/ui/MergeRequestPersonView.vue:44",
      "risk": "The only platform-dependent code in the view is the failure text. Nothing macOS-specific is in the pick path, but WKWebView behaviour on macOS was not observed."
    },
    {
      "location": "docs/slices/request-mr-review-launch.md part A",
      "risk": "The explanation depends on part A: review mode must stop setting Reviewer and Draft so the view lists all shown rows. If the owner still sees the same order after part A, reopen with their data (picked person, rows shown)."
    }
  ]
}
