# Release076Verify

Agent output (`agent://Release076Verify`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-02T21-01-30-430Z_01a2388f-fdbe-7633-94b9-2bd42c5fae5e/Release076Verify.md), collected 2026-12-03T12:15:15.958Z.

{
  "gate": "pass",
  "failures": [],
  "smoke": [
    {
      "recipe": "1. just check + readmer check",
      "observed": "HEAD ea1bbe65 (on 39856262 chore(release): 0.7.6), `git status --short` empty. `just check` EXIT=0 (84 s): nextest `Summary [16.345s] 1635 tests run: 1635 passed, 65 skipped`; vitest `Test Files 317 passed (317)` / `Tests 4851 passed (4851)`; hooks-test `tests 18 pass 18 fail 0`. `readmer check` READMER=0.",
      "pass": true
    },
    {
      "recipe": "2. scripts/third-party-licenses.sh && git diff --exit-code THIRD_PARTY_LICENSES.txt",
      "observed": "script LIC=0; git diff --exit-code DIFF=0, no output; tree still clean.",
      "pass": true
    },
    {
      "recipe": "3. cargo tauri build --bundles deb",
      "observed": "BUILD=0; `Finished 1 bundle at: target/release/bundle/deb/yamt_0.7.6_amd64.deb (7.24 MiB)`; file is 7590892 bytes; bsdtar control: `Version: 0.7.6`; `target/release/yamt --version` → `yamt 0.7.6`.",
      "pass": true
    },
    {
      "recipe": "4a. start-app r76-mr --binary target/release/yamt --range '!12' --glab merge-requests",
      "observed": "Display :3. Page: `!12` `Reminders before a card is due` `feature → main`, 13 files, `0 of 13 reviewed`. Reviewed on config, then data/big.txt → `2 of 13 reviewed`. ⋮ More actions → Copy unreviewed paths; xclip -display :3 (265 bytes, no trailing newline): docs/current.md docs/keys.md docs/legacy.txt public/logo.png src/api/mockBoards.ts src/board/board.ts src/board/reminders.ts tools/build.sh tools/deploy.sh tools/setup.cmd vendor/ui (11). Shot /tmp/r76-mr.png (page). stop: driver and xvfb stopped.",
      "pass": true
    },
    {
      "recipe": "4b. target/release/yamt --mr=12 --unreviewed --repo rr (fake glab); '--diff=!99' --unreviewed",
      "observed": "--mr=12: EXIT=0, 11 lines (the same 11 paths, each ending in \\n), stderr 0 bytes; `cmp` with the copied text + '\\n' → BYTE_EQUAL. '--diff=!99': EXIT=2, stdout 0 bytes, stderr `yamt: !99 is not an open merge request of this repository's GitLab project.`",
      "pass": true
    },
    {
      "recipe": "5. leftovers + cleanup",
      "observed": "`ps -eo pid,args | grep -E 'yamt|Xvfb|WebKitWebDriver|tauri-driver|dbus-daemon'` → no matches; removed /tmp/yamt-rel-0.7.6 (ls: No such file or directory); no /tmp/yamt-app-session-r76* left. /tmp/r76-*.log and /tmp/r76-mr.png are outside that folder and still exist.",
      "pass": true
    }
  ],
  "environment": "Linux 7.3.6-arch1-1 x64; rustc 1.99.0. A later `rustc -V` made rustup auto-install toolchain 1.99.0; worth a look, nothing failed. node v26.14.0, pnpm 12.0.0; private Xvfb :3 with tauri-driver. Owner only (CI): macOS and Windows test runs and builds. No mutation run (VF7)."
}
