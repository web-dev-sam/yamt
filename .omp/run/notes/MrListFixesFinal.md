# MrListFixesFinal

Agent output (`agent://MrListFixesFinal`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-07T11-28-34-760Z_01a25043-41c8-70d7-9791-3f127c29f649/MrListFixesFinal.md), collected 2026-12-07T13:34:10.317Z.

{
  "gate": "fail",
  "failures": [
    {
      "step": "A. just check → recipe `deny` (fmt-check, clippy, test passed; bindings-check…hooks-test never ran: the gate stops at deny)",
      "excerpt": "error[vulnerability]: Deserializing RawValue from Map skips JSON validation\n    ┌─ /home/wds/Projects/yamt/Cargo.lock:261:1\n261 │ serde_json 1.0.151 registry+https://github.com/rust-lang/crates.io-index\n    ├ ID: RUSTSEC-2026-0649\nerror[vulnerability]: Parsing Value from untrusted input can overflow stack\n    ┌─ /home/wds/Projects/yamt/Cargo.lock:261:1\n261 │ serde_json 1.0.151 …\n    ├ ID: RUSTSEC-2026-0650\n…\nadvisories FAILED, bans ok, licenses ok, sources ok\nerror: recipe `deny` failed on line 22 with exit code 1\n[INFERENCE] new RustSec advisories against serde_json 1.0.151, not code from this feature; the fix is a serde_json bump in Cargo.lock."
    },
    {
      "step": "D. Resolve !42 in the real app (scenario tests/glab/local-conflicts)",
      "excerpt": "Clicking Resolve on !42 opened no merge window. Toast: \"!42 / Due dates on cards / glab failed: fake glab: the scenario has no answer graphql-merge-request-42.json\". Last call in glab calls.log: `argv: api graphql -f query=query MergeRequestBranches($fullPath: ID!, $iid: String!) { project(fullPath: $fullPath) { mergeRequest(iid: $iid) { state sourceBranch targetBranch sourceProjectId targetProjectId } } } -f fullPath=taskboard/taskboard -f iid=42`. tests/glab/local-conflicts/ holds only graphql-page-1.json and project.json. With no merge window, the sidebar and toolbar check could not run. git status --porcelain was empty afterwards. Screenshot: /tmp/yamt-vf-cc/d-display.png"
    },
    {
      "step": "E. Part B: a refusal toast disappeared without being closed",
      "excerpt": "Toasts before: [alert !624, alert !639, alert !638, alert !637]. Show Diff --nth 4 (the !636 row) changed nothing. Show Diff --nth 5 (the !635 row) then left [\"alert: !639 …\",\"alert: !638 …\",\"alert: !637 …\"]: the !624 refusal was gone and no new toast appeared. The request says a refusal stays until closed and the oldest is dropped only by a fifth toast. Screenshot: /tmp/yamt-vf-cc/e-five-light.png"
    }
  ],
  "smoke": [
    {
      "recipe": "A. just check",
      "observed": "exit 1 at `deny`: RUSTSEC-2026-0649 and RUSTSEC-2026-0650 against serde_json 1.0.151 (Cargo.lock:261). The later gate recipes did not run.",
      "pass": false
    },
    {
      "recipe": "B1. start-fixture --name cc --diff --mr list --size 1600x1000; !636 / !639 labels",
      "observed": "!636: \"Has conflicts. Also blocked: discussions are unresolved\\nTo resolve: 12 lines added, 3 removed, 8 conflict lines\\n7 conflicting files:\\nsrc/board/card.ts\\nsrc/board/column.ts\\nsrc/board/lane.ts\\nsrc/api/tasks.ts\\ndocs/board.md\\nand 2 more\\n1 file not counted: not text\" (10 lines). !639: \"Has conflicts\\nyamt could not count its lines: its branch changed since GitLab last looked\".",
      "pass": true
    },
    {
      "recipe": "B2. hover !636 icon, shot dark + light",
      "observed": "Tooltip .hover-tooltip at rect [1250,144,1600,349] in a 1600x964 viewport; its right edge is at the window edge. sw=cw=348 and sh=ch=203: nothing overflows. 10 lines, none clipped. Tooltip pixel: dark rgb(23,22,28), light rgb(255,255,255). Shots: /tmp/yamt-vf-cc/b-636-dark.png, b-636-dark2.png, b-636-light.png",
      "pass": true
    },
    {
      "recipe": "B3. start-fixture --mr local: !640 at once / after 1.5 s, !638 after",
      "observed": "At once: !640 \"Has conflicts\\nyamt is still merging it to count its lines\"; !638 \"Ready to merge\". After 1.5 s: !640 \"No conflicts (checked locally). GitLab has not checked the rest yet\"; !638 \"Has conflicts\\nTo resolve: 0 lines added, 0 removed, 4 conflict lines\\n1 conflicting file:\\nsrc/board/card.ts\".",
      "pass": true
    },
    {
      "recipe": "C1. real app (start-app --diff --dir /tmp/yamt-vf-cc/cc --glab local-conflicts): labels vs README",
      "observed": "Log: `local conflict check summary=10 rows: 6 merges, 3 refs fetched, 0 remembered, 1 moving, 1 kept`. !40 \"To resolve: 1 line added, 1 removed, 16 conflict lines\\n9 conflicting files:\\nassets/logo.bin\\nsrc/board/card.ts\\nsrc/many/f1.ts\\nf2.ts\\nf3.ts\\nand 4 more\\n1 file not counted: not text\". !42 \"0 added, 0 removed, 4 conflict lines\\n1 conflicting file:\\nsrc/board/card.ts\". !44 headMoved words. !47 \"…; it is a draft\" plus !42's counts. !49 \"…does not name its latest commit\". All match the README.",
      "pass": true
    },
    {
      "recipe": "C2. hover !40, shot dark + light",
      "observed": "Tooltip rect [1258,171,1600,376] in a 1600x1000 viewport. sw=cw=340, sh=ch=203, 10 lines. Background dark rgb(23,22,28), light rgb(255,255,255). Shots: /tmp/yamt-vf-cc/c-40-dark.png, /tmp/yamt-vf-cc/c-40-light.png",
      "pass": true
    },
    {
      "recipe": "C3. Refresh once + snapshots (RK52)",
      "observed": "Second log line: `local conflict check summary=10 rows: 0 merges, 0 refs fetched, 8 remembered, 1 moving, 1 kept`. Labels before and after Refresh are byte-identical (cmp). After stop: refs-same, status-same (empty), head-same (ref: refs/heads/develop), fetch-same (FETCH_HEAD absent both times).",
      "pass": true
    },
    {
      "recipe": "D. Resolve !42 → merge window agrees",
      "observed": "No merge window opened. Toast: \"glab failed: fake glab: the scenario has no answer graphql-merge-request-42.json\". git status --porcelain is empty. /tmp/yamt-vf-cc/d-display.png",
      "pass": false
    },
    {
      "recipe": "E-A. start-fixture --name ab --diff --mr list --open-mr --size 1280x800: Clear filters",
      "observed": "Start: search \"\", \"40 of 40 merge requests\", no Clear button. Ready + \"card\": \"15 of 40\", Clear shown. After Clear filters: search \"\", \"40 of 40\", All pressed, button hidden. Search \"week\" alone: \"4 of 40\", Clear shown. After Clear filters: search \"\", \"40 of 40\".",
      "pass": true
    },
    {
      "recipe": "E-B. toasts: !624 refusal, ×, twice, Show Diff, !640 success, 8 s",
      "observed": "!624: one role=alert toast at rect [820,648,1268,752] in a 1280x764 viewport, colour rgb(246,107,113), row text without the message. × leaves []. Two Resolves leave one toast. Show Diff added alerts for !639 and !638. Resolve !640 added a status toast \"Merging main into feature/fixture-640 in a new window.\" (4 toasts), gone about 9.5 s later. !637 made 4 again. Then !624 vanished with no new toast (see failures). Shots: /tmp/yamt-vf-cc/e-toast624-dark.png, e-four-dark/light.png, e-five-light/dark.png",
      "pass": false
    },
    {
      "recipe": "Owner check (handed on, not run)",
      "observed": "On the GitLab playground (scripts/gitlab-playground.sh), make a merge request whose branch and target change the same lines of two files and one more line apart. Without opening it, hover its conflict icon in yamt's list. The numbers and paths should match what Resolve's merge window then shows.",
      "pass": false
    }
  ],
  "environment": "HEAD 22350108 (only .omp/run/slices.json modified); rustc 1.99.0 (b940084d7 2026-09-28); node v26.14.0; pnpm 12.0.0; MiniBrowser /usr/lib/webkitgtk-6.0/MiniBrowser present; app-session on private Xvfb :3; debug app built with cargo tauri build --debug --no-bundle after the gate; theme switched in sessions via documentElement.dataset.theme."
}
