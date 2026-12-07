# MrConflictCountsWeb

Agent output (`agent://MrConflictCountsWeb`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-07T11-28-34-760Z_01a25043-41c8-70d7-9791-3f127c29f649/MrConflictCountsWeb.md), collected 2026-12-07T13:13:44.297Z.

{
  "summary": "Hovering a conflict icon on the merge-request list now shows yamt's counts under line 1: the To resolve line, the conflicting files and their paths, \"and n more\" and the files not counted. When there are no counts it shows why (checking, or one of eight other reasons). `readiness.ts` holds copies of the generated `ConflictCount` and `NotCountedReason` shapes and one table of reason words. `size.ts` now exports `counted`. The fixture's conflict rows carry counts. The ui/AGENTS.md wording fix for finding #2634 is in.",
  "files_changed": [
    "frontend/src/mergeRequests/internal/readiness.ts",
    "frontend/src/mergeRequests/internal/readiness.test.ts",
    "frontend/src/mergeRequests/internal/size.ts",
    "frontend/src/mergeRequests/internal/rowAction.test.ts",
    "frontend/src/mergeRequests/AGENTS.md",
    "frontend/src/ipc/fixtureMergeRequestData.ts",
    "frontend/src/ipc/fixtureMergeRequestData.test.ts",
    "frontend/src/ipc/fixtureMergeRequests.test.ts",
    "frontend/src/ipc/mergeRequestDomain.test.ts",
    "frontend/src/ipc/AGENTS.md",
    "frontend/src/ui/mergeRequests.test.ts",
    "frontend/src/ui/AGENTS.md"
  ],
  "tests_added": [
    {
      "name": "readiness.test.ts: a counted conflict lists its line counts, its five paths, the paths beyond them and the files not counted",
      "proves": "The file total is paths plus morePaths; \"and 2 more\" and \"2 files not counted: not text\" use the plural; the lines come in order."
    },
    {
      "name": "readiness.test.ts: exactly five paths and none beyond have no 'more' line",
      "proves": "No \"and 0 more\" line."
    },
    {
      "name": "readiness.test.ts: one of each count reads in the singular, and 'removed' never changes",
      "proves": "\"1 line added\", \"1 conflict line\", \"1 conflicting file:\" and \"1 file not counted: not text\"; \"1 removed\" stays as is."
    },
    {
      "name": "readiness.test.ts: no file left out as not text leaves no not-text line, also when paths lie beyond the five",
      "proves": "notText 0 adds no line."
    },
    {
      "name": "readiness.test.ts: a count naming no file says git names none / only paths beyond the five still list the counts",
      "proves": "\"git names no conflicting file\" appears only when paths is empty and morePaths is 0."
    },
    {
      "name": "readiness.test.ts: line 1 keeps its other blocker above the counts (+ semicolon and quoted-status tests)",
      "proves": "The \"Also blocked\" line 1 is unchanged and stays above the counts."
    },
    {
      "name": "readiness.test.ts: a conflict … not counted yet says yamt is still merging it; test.each over the nine reasons",
      "proves": "The checking words and each reason's exact words appear on line 2."
    },
    {
      "name": "readiness.test.ts: a conflicting row keeps the conflict icon whatever its count",
      "proves": "readinessIcon is git-merge-conflict for every count kind, with and without a draft blocker."
    },
    {
      "name": "fixtureMergeRequestData.test.ts: the readiness cycle … with their conflict counts …",
      "proves": "!640 is checking, !639 is headMoved, !636 is counted; draft !620 keeps !636's count."
    },
    {
      "name": "fixtureMergeRequests.test.ts: ?mr=local sends its three checked rows 1,000 ms after its end, !638's with its count",
      "proves": "!638's checked row arrives counted: 4 conflict lines in src/board/card.ts."
    }
  ],
  "smoke_evidence": [
    {
      "command": "pnpm -C frontend lint; pnpm -C frontend typecheck; pnpm -C frontend test",
      "observed": "lint exit 0 (oxlint --type-aware && eslint --max-warnings 0); typecheck `vue-tsc -b` no output; test: Test Files 319 passed (319), Tests 4881 passed (4881)."
    },
    {
      "command": "just app-session start-fixture --name cc --diff --mr list --open-mr --size 1600x1000; read span[aria-label] per row",
      "observed": "!640 \"Has conflicts\\nyamt is still merging it to count its lines\"; !639 \"Has conflicts\\nyamt could not count its lines: its branch changed since GitLab last looked\"; !636 \"Has conflicts. Also blocked: discussions are unresolved\\nTo resolve: 12 lines added, 3 removed, 8 conflict lines\\n7 conflicting files:\\nsrc/board/card.ts\\nsrc/board/column.ts\\nsrc/board/lane.ts\\nsrc/api/tasks.ts\\ndocs/board.md\\nand 2 more\\n1 file not counted: not text\""
    },
    {
      "command": "hover span[aria-label^=\"Has conflicts. Also blocked\"] --nth 0; shot dark, then data-theme=light, shot",
      "observed": "/tmp/cc-shots/fixture-636-dark.png and fixture-636-light.png: the tooltip shows the 10 lines one per line (\"and 2 more\", \"1 file not counted: not text\"), on a dark box and on a light box."
    },
    {
      "command": "just app-session start-fixture --name cl --diff --mr local --open-mr; read labels at once, then after 1.5 s",
      "observed": "At once: !640 \"Has conflicts\\nyamt is still merging it to count its lines\", !638 \"Ready to merge\". After 1.5 s: !640 \"No conflicts (checked locally). GitLab has not checked the rest yet\"; !638 \"Has conflicts\\nTo resolve: 0 lines added, 0 removed, 4 conflict lines\\n1 conflicting file:\\nsrc/board/card.ts\". Both fixture sessions stopped."
    },
    {
      "command": "scripts/local-conflicts-repo.sh /tmp/yamt-cc; cargo tauri build --debug --no-bundle; just app-session start-app --name cc --diff --dir /tmp/yamt-cc --glab local-conflicts --mr",
      "observed": "Log line \"local conflict check summary=10 rows: 6 merges, 3 refs fetched…\". !40 \"Has conflicts\\nTo resolve: 1 line added, 1 removed, 16 conflict lines\\n9 conflicting files:\\nassets/logo.bin\\nsrc/board/card.ts\\nsrc/many/f1.ts\\nsrc/many/f2.ts\\nsrc/many/f3.ts\\nand 4 more\\n1 file not counted: not text\"; !49 \"…: GitLab or the remote does not name its latest commit\"; !44 \"…: its branch changed since GitLab last looked\""
    },
    {
      "command": "(same real-app session) read !42, !47; hover !40; shot; click Refresh; re-read; stop",
      "observed": "!42 \"Has conflicts\\nTo resolve: 0 lines added, 0 removed, 4 conflict lines\\n1 conflicting file:\\nsrc/board/card.ts\"; !47 \"Has conflicts. Also blocked: discussions are unresolved; it is a draft\\n\" followed by !42's counts. /tmp/cc-shots/app-40.png shows the !40 tooltip. After Refresh the second check log line read \"0 merges, 8 remembered\", and `cmp` of the labels before and after printed SAME. Session stopped."
    }
  ],
  "mutation": {
    "command": "just mutants HEAD (stryker, 3 files: readiness.ts, size.ts, fixtureMergeRequestData.ts): 257 killed, 199 survived, 4 no coverage; size.ts 100%",
    "survivors": [
      "readiness.ts:106-117 NOT_COUNTED_TEXTS strings — equivalent: static module mutants the vitest runner never re-evaluates (#732). Blanking tooSlow by hand failed its test.each case; reverted.",
      "fixtureMergeRequestData.ts:140-160 READINESS counts — equivalent: static table (#732); unchanged lines 142-143 survive too. Changing !639's count by hand failed the cycle test; reverted.",
      "fixtureMergeRequestData.ts:167-183 LOCAL_CHECKED !638 — equivalent: static table (#732). Changing conflicting 4→0 by hand failed the ?mr=local test; reverted."
    ]
  },
  "acceptance_not_run": [],
  "deviations_from_brief": [
    "The brief calls !636's label \"nine lines\". The specified fixture (5 paths, morePaths 2, notText 1) gives 10 lines with line 1, 9 after it, and that is what was observed.",
    "NOT_COUNTED_TEXTS is a Record over all nine kinds, as the brief says. Its value for checking is the whole checking sentence; the other eight values are the shared prefix \"yamt could not count its lines: \" plus the reason.",
    "ConflictCount, NotCountedReason and LineCounts are not exported from index.ts: nothing outside mergeRequests/ needs them. Tests derive the types from Readiness with Extract.",
    "Docs keeper, architecture §4: the conflict icon's hover (readinessText) shows the count lines or one not-counted reason (\"yamt is still merging it to count its lines\" while checking); the window sums nothing.",
    "Docs keeper, architecture §5: the fixture's !640 is checking, !639 is headMoved, !636 is counted (12/3/8, five paths, 2 more, 1 not text), and ?mr=local's !638 is counted (4 conflict lines in src/board/card.ts).",
    "ui/mergeRequests.test.ts: the closed-page check of !638 now uses a counted readiness, as Rust would send, instead of a bare conflicts value."
  ],
  "open_risks": [
    {
      "location": "frontend/src/ipc/fixtureMergeRequestData.ts:1-296",
      "risk": "The file is now 296 lines; the cap is 300 (max-lines). The next fixture addition will need a split."
    },
    {
      "location": "frontend/src/mergeRequests/internal/size.ts:7",
      "risk": "`counted(count, one, many)` has two string parameters that can be swapped without a type error (TS7). The brief said to export it unchanged, so it stays positional."
    }
  ]
}
