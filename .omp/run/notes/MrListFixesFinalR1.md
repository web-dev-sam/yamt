# MrListFixesFinalR1

Agent output (`agent://MrListFixesFinalR1`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-07T11-28-34-760Z_01a25043-41c8-70d7-9791-3f127c29f649/MrListFixesFinalR1.md), collected 2026-12-07T13:40:48.214Z.

{
  "gate": "pass",
  "failures": [
    {
      "step": "D. Resolve agrees: hover label of !21 in scenario mr-conflicts has no counts to compare",
      "excerpt": "App log: `INFO yamt_merge_requests::check: local conflict check summary=11 rows: 0 merges, 0 refs fetched, 0 remembered, 0 moving, 11 kept`. !21 icon label verbatim: \"Has conflicts\\nyamt could not count its lines: GitLab or the remote does not name its latest commit\" (every row in this scenario says the same: !32, !31, !29 …). The hover shows no paths and no conflict lines, so the step's comparison (hover paths = sidebar, hover conflict lines = toolbar counts) cannot be made. [INFERENCE] tests/glab/mr-conflicts gives no diffHeadSha, so the local check keeps every row (11 kept, 0 merges)."
    },
    {
      "step": "D. Abort from the merge window / status --porcelain empty afterwards",
      "excerpt": "app-session drives only the WebDriver window (the compare window), and has no command to switch to the merge window, so I could not press Abort there. After `just app-session stop --name rc`, `git -C /tmp/yamt-vf-rp/rc status --porcelain` printed:\nUU src/board/card.ts\nA  src/board/priority.ts\n(the merge Resolve started was still in progress because nothing aborted it). Repository left as is; I did not run git merge --abort."
    },
    {
      "step": "E-B. A click meant for a row went to a toast's Dismiss button: !624 is closed by the click, not on its own",
      "excerpt": "Before the !635 click: toasts [alert !624 rect 820,388,448,105; alert !639 820,501; alert !638 820,574; alert !637 820,687]. Probe for Show Diff on row !635: {\"hit\":false,\"hitEl\":\"<button type=\\\"button\\\" aria-label=\\\"Dismiss\\\" …\",\"centre\":[1249,406],\"inToast\":true}. app-session then clicked at viewport {x:1249,y:406}. Afterwards: [alert !639, alert !638, alert !637]. The !624 toast was gone. The point (1249,406) is inside the !624 toast, at its × (Dismiss). So the WebDriver click on !635's Show Diff landed on !624's Dismiss. Also covered: the second 'Resolve !624' click at (1209,745) hit `<li role=\"alert\">` (the !624 toast itself). The toast count stayed at one, so the 'twice → one toast' check is not proven by that click."
    }
  ],
  "smoke": [
    {
      "recipe": "A. just check (whole gate) at ed0ae403",
      "observed": "EXIT 0 in 155.72s. The log has `advisories ok, bans ok, licenses ok, sources ok` (deny passes now). It runs through to hooks-test: `ℹ tests 18 ℹ pass 18 ℹ fail 0`. The full log has no `^error` line.",
      "pass": true
    },
    {
      "recipe": "D. start-app --name rc --diff --dir /tmp/yamt-vf-rp/rc --glab mr-conflicts --mr; Resolve !21",
      "observed": "Build exit 0. Log: `summary=11 rows: 0 merges, … 11 kept`. !21 label: \"Has conflicts\\nyamt could not count its lines: GitLab or the remote does not name its latest commit\". Resolve probe: hit true at (1529,680). Toast: \"Merging main into feature/due-dates in a new window.\" Display shot /tmp/yamt-vf-rp/d-display.png shows the merge window: sidebar `src/board/card.ts` only, toolbar \"2 conflicts\". The hover had nothing to compare with that. Abort was not driven (see failures).",
      "pass": false
    },
    {
      "recipe": "E-B run 1: Resolve !624, Show Diff !639 !638 !637 !636 !635 (no ×, no !640)",
      "observed": "!624 hit at (1209,745), toast [820,648,448,105]. Show Diff on !639/!638/!637 at y=144/196/249 each added an alert. Their probes errored in my selector, but the points are above the toasts' top at y=388. !636 (1249,301) hit, no change. !635 (1249,354) hit, no change. !624 stayed: [!624, !639, !638, !637]. Shot /tmp/yamt-vf-rp/e-after635.png",
      "pass": true
    },
    {
      "recipe": "E-B run 2 (the earlier sequence): !624, ×, !624 twice, !639, !638, Resolve !640, 11 s, !637, !636, !635",
      "observed": "!624 (1209,745) hit. × Dismiss (1247,669) hit → []. !624#1 hit, 1 toast. !624#2 hit the <li role=alert> toast, still 1. !639, !638 hit. !640 (1209,143) hit, status toast, gone by 11 s. !637 (1249,301) hit, 4 alerts. !636 (1249,353) hit, no change. !635 (1249,406) hit the !624 toast's Dismiss → !624 removed. !624 vanished because a click landed on its ×, not on its own. Shot /tmp/yamt-vf-rp/e-seq2-end.png",
      "pass": false
    }
  ],
  "environment": "HEAD ed0ae403 (` M .omp/run/slices.json` only). rustc 1.99.0 (b940084d7 2026-09-28), node v26.14.0, pnpm 12.0.0. Debug app built after the gate with cargo tauri build --debug --no-bundle (exit 0). app-session private Xvfb :3; MiniBrowser for fixture. Every session stopped. Scratch /tmp/yamt-vf-rp (rc left mid-merge)."
}
