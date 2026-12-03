# UnreviewedFlagVerify

Agent output (`agent://UnreviewedFlagVerify`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-02T21-01-30-430Z_01a2388f-fdbe-7633-94b9-2bd42c5fae5e/UnreviewedFlagVerify.md), collected 2026-12-03T10:25:50.318Z.

{
  "gate": "pass",
  "failures": [],
  "smoke": [
    {
      "recipe": "A. just check (HEAD 77b40ef3, clean tree)",
      "observed": "exit 0. nextest: `Summary [  15.941s] 1635 tests run: 1635 passed, 65 skipped`. vitest: `Test Files  317 passed (317)` / `Tests  4851 passed (4851)`. hooks-test: 18 pass, 0 fail. Log: /tmp/uv-check.log. Then ran `cargo tauri build --debug --no-bundle`: exit 0.",
      "pass": true
    },
    {
      "recipe": "B. setup: range-repo.sh, fresh HOME, fake glab",
      "observed": "range-repo.sh exit 0. rr=/tmp/tmp.HQhin0Ir79/rr, home=/tmp/tmp.TF7w4cqCxm.",
      "pass": true
    },
    {
      "recipe": "C.1 start-app --name uv --range '!12' --repo $rr --glab merge-requests --home $home",
      "observed": "Display :3. Header: `!12 Reminders before a card is due`, `feature → main +64 −67`. List: config, data/big.txt, docs/current.md, docs/keys.md (R from docs/shortcuts.md), docs/legacy.txt, public/logo.png, src/api/mockBoards.ts, src/board/board.ts, src/board/reminders.ts, tools/build.sh, tools/deploy.sh, tools/setup.cmd, vendor/ui. `0 of 13 reviewed`. Page shot: /tmp/uv-c1.png.",
      "pass": true
    },
    {
      "recipe": "C.2 mark the first two files Reviewed, then stop",
      "observed": "Marked config and data/big.txt → `2 of 13 reviewed` (shot /tmp/uv-c2.png). Stopped. reviewed.json sha256 5d72fed5…7a41; lock is empty (e3b0c442…b855).",
      "pass": true
    },
    {
      "recipe": "C.3 start-app … --mr",
      "observed": "Opened on the merge-request page: `Merge requests … 5 of 5 merge requests`, rows !13, !12, !11, !9, !8. Shot /tmp/uv-c3.png. Stopped.",
      "pass": true
    },
    {
      "recipe": "C.4 with the !12 window open: yamt '--diff=!12'",
      "observed": "stderr shows 2 INFO lines (`yamt_merge_requests::detect: a remote on GitLab remote=origin`, `…project: asked glab for the login and the project outcome=\"found\"`), then `yamt: !12 is already open in another yamt window.`. exit 2.",
      "pass": true
    },
    {
      "recipe": "D.1 yamt '--diff=!12' --unreviewed --repo $rr, plus ⋮ copy",
      "observed": "exit 0, empty stderr. stdout, each line ending in newline: docs/current.md docs/keys.md docs/legacy.txt public/logo.png src/api/mockBoards.ts src/board/board.ts src/board/reminders.ts tools/build.sh tools/deploy.sh tools/setup.cmd vendor/ui. In list view, ⋮ `Copy unreviewed paths` (clipboard text captured) gave the same lines joined by \\n with no final newline. That text plus one newline is byte-equal to stdout (cmp).",
      "pass": true
    },
    {
      "recipe": "D.2 same command with the window open",
      "observed": "exit 0, empty stderr, stdout byte-equal to D.1. Window stopped.",
      "pass": true
    },
    {
      "recipe": "D.3 marks-folder checksums before and after D.1",
      "observed": "Identical before and after: reviewed.json 5d72fed581910a551650c9602fbf566d642c9ac96b14006cdfd89021d1587a41; lock e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855 (both under reviewed/rr-a522ded0e95b2524/761a279f9b88c018/).",
      "pass": true
    },
    {
      "recipe": "D.4 fresh home, mark every file of 5f9d381..feature~1 --review-of 'taskboard/taskboard!12', then D.1's command",
      "observed": "Window `!12 7685b25 → 5f9d381`, marked to `12 of 12 reviewed`, stopped. Command: exit 0, empty stderr. stdout: config, data/big.txt, docs/current.md, docs/legacy.txt, public/logo.png, tools/build.sh, tools/deploy.sh, tools/setup.cmd, vendor/ui. These are the 9 `wanted` paths at src-tauri/src/unreviewed/tests.rs:134, in the same order.",
      "pass": true
    },
    {
      "recipe": "D.5 mark every file in the '!12' window, then D.1's command",
      "observed": "Marked to `13 of 13 reviewed`, stopped. Command: exit 0, 0 bytes on stdout, empty stderr.",
      "pass": true
    },
    {
      "recipe": "D.6 !99, !15, a folder with no GitLab remote",
      "observed": "All three exit 2 with empty stdout. `yamt: !99 is not an open merge request of this repository's GitLab project.`; `yamt: !15 is not an open merge request of this repository's GitLab project.`; `yamt: /tmp/tmp.fV9sMki8Xj is not in a git repository with a remote on a GitLab server`.",
      "pass": true
    },
    {
      "recipe": "D.7 refused flags and --help",
      "observed": "All exit 2, each with usage. `--unreviewed` and `--unreviewed --mr` → `--unreviewed goes with --diff=!<iid> or --mr=<iid>`; with `--repo` added, `--unreviewed --mr` gives `--diff compares pasted text and takes no --repo` instead. `--ai` → `--unreviewed opens no window and takes no --ai`. `--review-of=x!1` → `…take no --review-of, …`. `!0` → `--diff=!0: give a merge request number…`. `--mr=x` → `--mr=x: give a merge request number…`. `--mr=12 '--diff=!12'` → `…not more`. `--help`: exit 0, shows both `'--diff=!<iid>'` lines, `--mr=<iid>` and `--unreviewed`.",
      "pass": true
    },
    {
      "recipe": "D.8 … | head -1; echo ${PIPESTATUS[0]}",
      "observed": "Fresh home h9 with the same 2 marks; D.1 output there is byte-equal to D.1. Pipe printed `docs/current.md` then `0`. No panic, stderr empty.",
      "pass": true
    },
    {
      "recipe": "D.9 yamt --mr=12 --unreviewed --repo $rr (unquoted)",
      "observed": "exit 0, empty stderr, stdout byte-equal to D.1 (11 paths).",
      "pass": true
    }
  ],
  "environment": "Arch Linux 7.3.6 x64; rustc 1.99.0, node v26.14.0, pnpm 12.0.0; HEAD 77b40ef3, clean tree. Windows ran only on private Xvfb :3 via just app-session, using the debug build. Fake glab from tests/glab/merge-requests."
}
