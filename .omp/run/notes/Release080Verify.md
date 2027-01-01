# Release080Verify

Agent output (`agent://Release080Verify`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-31T21-12-25-171Z_01a2cdf2-6753-73bc-b30e-c504e70edacf/Release080Verify.md), collected 2027-01-01T14:44:16.470Z.

{
  "gate": "pass",
  "failures": [],
  "smoke": [
    {
      "recipe": "1. just check + readmer check",
      "observed": "HEAD 47ea81a3 (only change in the tree: ` M .omp/run/slices.json`). `just check` → check=0, its last lines are hooks-test: `ℹ tests 18 ℹ pass 18 ℹ fail 0`. `readmer check` → readmer=0.",
      "pass": true
    },
    {
      "recipe": "2. scripts/third-party-licenses.sh && git diff --exit-code THIRD_PARTY_LICENSES.txt",
      "observed": "lic=0, diff=0 (no diff)",
      "pass": true
    },
    {
      "recipe": "3. cargo tauri build --bundles deb",
      "observed": "build=0; `Finished 1 bundle at: .../target/release/bundle/deb/yamt_0.8.0_amd64.deb (7.34 MiB)`. Read with bsdtar: control `Version: 0.8.0`; yamt.desktop `Exec=yamt --last-project`. `target/release/yamt --version` → `yamt 0.8.0`",
      "pass": true
    },
    {
      "recipe": "4. start-app r080-act, release binary, --diff --glab mr-activity --mr, repo with gitlab.example remote",
      "observed": "Picked Me (Sam Doe), days input set to 365. Dots per row: `110:1 109:1 108:1 107:0 106:0 105:1 104:0`, as the README scenario names. Button: `Your activity, last 365 days. !107 was not read: glab failed: GitLab sent no merge request !107.`, icon red. Hover on !108: `Added 4 commits / Edited the title / Marked as draft / Commented on Overview`; newest on top, the oldest entry (Overview comment) at the bottom. Shot: /tmp/yamt-rel-0.8.0-shot.png (page). Picking the person closed the menu; I reopened it to set the range.",
      "pass": true
    },
    {
      "recipe": "5. stop + leftovers + remove scratch",
      "observed": "stop → `{\"stopped\":\"r080-act\",\"procs\":[tauri-driver stopped, xvfb stopped],\"folder\":\"removed /tmp/yamt-app-session-r080-act-JIHMGe\"}`. A ps grep for yamt-rel-0.8.0|r080|Xvfb|WebKitWebDriver|tauri-driver|dbus-daemon found nothing. Ran `rm -rf /tmp/yamt-rel-0.8.0`, and ls now reports it missing. The screenshot sits outside the scratch folder, so it is kept.",
      "pass": true
    }
  ],
  "environment": "Arch Linux, kernel 7.3.11; rustc 1.99.0 (b940084d7 2026-09-28); node v26.15.1; pnpm 12.0.0. The release app ran on private Xvfb :3 through tauri-driver. No mutation run, as the brief says (VF7). Only the owner can check the macOS and Windows tests and builds, which run in CI."
}
