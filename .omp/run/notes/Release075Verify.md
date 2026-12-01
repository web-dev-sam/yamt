# Release075Verify

Agent output (`agent://Release075Verify`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-01T07-51-30-946Z_01a23096-5f82-777d-b3d9-1a6f4940bb94/Release075Verify.md), collected 2026-12-01T08:34:47.559Z.

{
  "gate": "pass",
  "failures": [],
  "smoke": [
    {
      "recipe": "1. just check + readmer check",
      "observed": "`just check` EXIT=0. nextest: `Summary [14.733s] 1588 tests run: 1588 passed, 65 skipped`; vitest: `Test Files 316 passed (316)`, `Tests 4842 passed (4842)`; hooks-test: `ℹ tests 18 ℹ pass 18 ℹ fail 0`. `readmer check` printed nothing, READMER=0.",
      "pass": true
    },
    {
      "recipe": "2. scripts/third-party-licenses.sh && git diff --exit-code THIRD_PARTY_LICENSES.txt",
      "observed": "LIC=0, DIFF=0, no diff output.",
      "pass": true
    },
    {
      "recipe": "3. cargo tauri build --bundles deb",
      "observed": "BUILD=0; `Bundling yamt_0.7.5_amd64.deb ... (7.22 MiB)`; file target/release/bundle/deb/yamt_0.7.5_amd64.deb 7572602 bytes; bsdtar control: `Version: 0.7.5`; `target/release/yamt --version` → `yamt 0.7.5`.",
      "pass": true
    },
    {
      "recipe": "4a. Columns: start-app --name r75-dc --binary target/release/yamt --range main...feature",
      "observed": "Private display :3, board.ts. Widths before: left 648.5, handle 40, right 648.5, strip 1345. drag --dx 150 (x 923→1073) → 798.5,40,498.5; strip 1345. stop, restart same home, board.ts → 798.5,40,498.5 (remembered). double-click → 648.5,40,648.5. Shot r75-dc.png (page): left column visibly wider. stop: tauri-driver, xvfb stopped.",
      "pass": true
    },
    {
      "recipe": "4b. Shift in a text field: start-app --name r75-sh, same repo/home",
      "observed": "Tree view; click line number 18 → box focused, buttons Queue|Note|Cancel. WebDriver /actions keyDown \\uE008, R down/up (Shift held): value 'R', box Send|Note|Cancel, no other Queue/Send in page; 8 invisible folder counts unchanged, only file-row counts visible. Shot r75-sh.png: folder rows show no counts. DELETE /actions → Queue again. stop ok.",
      "pass": true
    },
    {
      "recipe": "5. Leftovers and cleanup",
      "observed": "After stop: ps grep for r75-|Xvfb|WebKitWebDriver|tauri-driver|dbus-daemon.*yamt|target/release/yamt empty; no /tmp/yamt-app-session-r75-*; /tmp/yamt-rel-0.7.5 removed (ls: No such file or directory). No pkill used.",
      "pass": true
    }
  ],
  "environment": "HEAD 30814512 (release 7656b9c2 + board commit), clean tree. rustc 1.99.0, node v26.14.0, pnpm 12.0.0, tauri-cli 2.13.0, Linux 7.3.6-arch1-1 x64; private Xvfb :3 via tauri-driver. Owner-only (CI): macOS and Windows test runs and builds. No mutation run (VF7)."
}
