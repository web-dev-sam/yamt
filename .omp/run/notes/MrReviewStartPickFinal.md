# MrReviewStartPickFinal

Agent output (`agent://MrReviewStartPickFinal`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-08T17-43-28-041Z_01a256c0-d629-738a-9f64-088ff15ad3b1/MrReviewStartPickFinal.md), collected 2026-12-08T18:16:26.687Z.

{
  "gate": "fail",
  "failures": [
    {
      "step": "hooks-test (just check, last recipe; every earlier recipe passed, the log has one `error: recipe` line)",
      "excerpt": "ℹ tests 18 / ℹ pass 17 / ℹ fail 1\n✖ failing tests:\ntest at ../.omp/hooks/test/hooks.test.ts:416:1\n✖ autoload budget: each autoloaded SKILL.md ≤ 10 KB, each agent's autoloaded total ≤ 28 KB (1.586526ms)\n  AssertionError [ERR_ASSERTION]: web-impl.md autoloads 28730 bytes\n      at TestContext.<anonymous> (/home/wds/Projects/yamt/.omp/hooks/test/hooks.test.ts:431:12)\n    code: 'ERR_ASSERTION', actual: false, expected: true, operator: '=='\nerror: recipe `hooks-test` failed on line 72 with exit code 1\n(full log /tmp/vf-check.log; this failure is in the agent docs budget, not in the spinner patch)"
    }
  ],
  "smoke": [
    {
      "recipe": "cargo tauri build --debug --no-bundle (after just check)",
      "observed": "BUILD 0; Finished `dev` profile; Built application at: /home/wds/Projects/yamt/target/debug/yamt",
      "pass": true
    },
    {
      "recipe": "Seed start (--home /tmp/vf-home2 --diff --dir /tmp/vf-repo --glab mr-review-mode --mr), then YAMT_LAUNCHER=1 start-app --last-project --glab mr-review-mode",
      "observed": "Window opened on the merge-request page: \"Back Merge requests Discussions just now Refresh … 8 of 8 merge requests … !97 … !96 … !95\". /tmp/vf-repo has origin git@gitlab.com:acme/widgets.git. Before seeding, a bare --last-project start said \"yamt has not opened a project yet\" (expected).",
      "pass": true
    },
    {
      "recipe": "Slow /tmp scenario copy (discussions .sleep 12, empty !90 node), reload, pick Anna Berg at once, default dark theme",
      "observed": "t=3433ms: busy \"true\", .animate-spin shown, label \"Sorted for Anna Berg's review: … (the discussions of 7 merge requests are still loading; they move when they arrive)\", rows !97 !96 !95 !94 !93 !92 !91 !90. t=17941ms: busy \"false\", no spin, no loading words, rows !96 !93 !91 !90 !97 !95 !94 !92. Shots: /tmp/vf-spin-loading-dark.png, /tmp/vf-spin-done-dark.png (person icon back).",
      "pass": true
    },
    {
      "recipe": "Same, light theme (restart with --settings '{\"theme\":\"light\"}', same home; pick remembered); hover the opener",
      "observed": "t=2850/3297 ms: busy \"true\", spin true, label has \"(the discussions of 7 merge requests are still loading; they move when they arrive)\"; the tooltip shows the same words on hover (/tmp/vf-light-loading.png). t=18935 ms: busy \"false\", spin false, no loading words, rows !96 !93 !91 !90 !97 !95 !94 !92 (/tmp/vf-light-done.png).",
      "pass": true
    },
    {
      "recipe": "Clear filters, then the same pick (dark and light)",
      "observed": "After Clear filters: label \"Review mode\", busy \"false\", rows !97…!90. After picking Anna Berg again: busy \"false\", spin false, rows !96 !93 !91 !90 !97 !95 !94 !92 at once, the same order as the start-up pick, in both themes (/tmp/vf-again-dark.png, /tmp/vf-light-again.png).",
      "pass": true
    },
    {
      "recipe": "Side observation: the slow copy without an answer for !90",
      "observed": "After the answers arrived: busy \"false\", label \"Not sorted for Anna Berg's review: the discussions of !90 could not be read. glab failed: GitLab sent no merge request !90\", rows unsorted. This is the failed state, expected for that scenario. Note: /tmp/vf-spin-*-light.png from that run are actually in the dark theme.",
      "pass": true
    }
  ],
  "environment": "rustc 1.99.0 (b940084d7 2026-09-28), node v26.14.0, pnpm 12.0.0; Linux x64 (Arch, kernel 7.3.6). The app runs on private display :3 through app-session/tauri-driver. Gate run at HEAD abc7d923 on a clean tree. The session was stopped and its folder removed."
}
