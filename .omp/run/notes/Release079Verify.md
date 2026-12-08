# Release079Verify

Agent output (`agent://Release079Verify`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-08T17-43-28-041Z_01a256c0-d629-738a-9f64-088ff15ad3b1/Release079Verify.md), collected 2026-12-08T18:23:49.874Z.

{
  "gate": "pass",
  "failures": [],
  "smoke": [
    {
      "recipe": "1. just check; readmer check",
      "observed": "just check: EXIT 0 (81 s); the last recipe, hooks-test, printed 'ℹ tests 18 ℹ pass 18 ℹ fail 0'. readmer check: exit 0.",
      "pass": true
    },
    {
      "recipe": "2. scripts/third-party-licenses.sh && git diff --exit-code THIRD_PARTY_LICENSES.txt",
      "observed": "'third-party-licenses: 357 Rust crates, 82 JS packages, 2 icon sets -> THIRD_PARTY_LICENSES.txt (745802 bytes)', exit 0; git diff --exit-code exit 0, no diff.",
      "pass": true
    },
    {
      "recipe": "3. cargo tauri build --bundles deb; bsdtar control/desktop; target/release/yamt --version",
      "observed": "BUILD 0, 'Bundling yamt_0.7.9_amd64.deb … (7.27 MiB)'. File exists (7622024 bytes). Control has 'Version: 0.7.9'. usr/share/applications/yamt.desktop has 'Exec=yamt --last-project'. `target/release/yamt --version` printed 'yamt 0.7.9'.",
      "pass": true
    },
    {
      "recipe": "4a. Seed: start-app r79-s, release binary, --diff --dir <scratch repo, gitlab origin> --glab mr-review-mode --mr; stop",
      "observed": "Page text: 'Back Merge requests Discussions just now Refresh … 8 of 8 merge requests … Card reminders !97 …'. stop: tauri-driver and xvfb stopped, folder removed.",
      "pass": true
    },
    {
      "recipe": "4b. YAMT_LAUNCHER=1 start-app r79-l --last-project, slow scenario copy (sleep 12, empty !90), reload, pick Anna Berg at once",
      "observed": "t=2854ms: busy \"true\", .animate-spin present, label 'Sorted for Anna Berg's review: … (the discussions of 7 merge requests are still loading; they move when they arrive)', rows !97 !96 !95 !94 !93 !92 !91 !90. Shot spin.png shows the spinner in the review button. t=19406ms: busy \"false\", no spinner, label has no loading words, rows !96 !93 !91 !90 !97 !95 !94 !92. Shot done.png shows the person icon back. Both shots were in the scratch folder, now removed.",
      "pass": true
    },
    {
      "recipe": "5. stop + cleanup",
      "observed": "stop r79-l: tauri-driver and xvfb 'stopped', children [], session folder removed. Afterwards `ps` matching yamt|Xvfb|tauri-driver|WebKitWebDriver|dbus-daemon showed nothing, and no /tmp/yamt-app-session-r79-* folder was left. Removed /tmp/yamt-rel-0.7.9 (ls: cannot access).",
      "pass": true
    }
  ],
  "environment": "rustc 1.99.0, node v26.14.0, pnpm 12.0.0; Arch x64. HEAD 89e39029 (docs) on top of release b5ee6646, clean tree. Private display :3. --glab takes only tests/glab names, so the slow copy went in by relinking <session>/glab/scenario. Owner only: macOS and Windows tests and builds (CI), the Dock start."
}
