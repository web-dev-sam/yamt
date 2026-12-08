# Release078Verify

Agent output (`agent://Release078Verify`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-08T10-48-16-838Z_01a25544-b8c6-745e-8a78-20f31eda65ef/Release078Verify.md), collected 2026-12-08T13:27:25.506Z.

{
  "gate": "pass",
  "failures": [],
  "smoke": [
    {
      "recipe": "1. just check + readmer check",
      "observed": "I ran `just check` once at HEAD 8467e5a5 (the docs commit on top of 47863185 'chore(release): 0.7.8'). It ended `golden run` ok on 10 cases, sfc-order, then hooks-test with 'ℹ tests 18 … pass 18 fail 0', and `EXIT 0`. `readmer check`: exit 0.",
      "pass": true
    },
    {
      "recipe": "2. scripts/third-party-licenses.sh && git diff --exit-code THIRD_PARTY_LICENSES.txt",
      "observed": "'third-party-licenses: 357 Rust crates, 82 JS packages, 2 icon sets -> THIRD_PARTY_LICENSES.txt (745802 bytes)', script exit 0, and git diff exit 0 (no diff).",
      "pass": true
    },
    {
      "recipe": "3. cargo tauri build --bundles deb",
      "observed": "Build exit 0, 'Bundling yamt_0.7.8_amd64.deb … (7.27 MiB)'. Read with bsdtar: control has 'Version: 0.7.8' and yamt.desktop has 'Exec=yamt --last-project'. `target/release/yamt --version` printed 'yamt 0.7.8'. `target/release/yamt --ai` printed 'yamt: unknown argument --ai' plus the usage text, exit 2.",
      "pass": true
    },
    {
      "recipe": "4a. start-app r78-c --binary target/release/yamt --diff --dir rc --glab mr-conflicts --mr --home …",
      "observed": "The MR page opened (11 of 11). Discussions starts at x=226, right of the 'Merge requests' title (ends at x=214). I clicked Drafts (3 of 11), then picked Lee Park in Review mode: still pressed=[Drafts], Reviewer filter still reads 'Reviewer'. The button's aria-label became \"Sorted for Lee Park's review: soonest due date first, then most discussions waiting for Lee Park, then …\"; it shows no visible text. Settings: AI agent Off → On, and settings.json got \"ai\": \"on\". Shots /tmp/r78-c.png and /tmp/r78-c-settings.png (page). Stopped.",
      "pass": true
    },
    {
      "recipe": "4b. start-app r78-l --binary target/release/yamt --last-project --glab mr-conflicts --home …",
      "observed": "The merge-request page opened on its own with the Drafts filter still set (3 of 11, Board themes / Draft: Calendar view / Draft: Keyboard help). The fake glab calls.log shows 'cwd: /tmp/yamt-rel-0.7.8/rc'. Under Back → Settings, AI agent showed On:true. Shot /tmp/r78-l.png (page). Stopped.",
      "pass": true
    },
    {
      "recipe": "5. cleanup",
      "observed": "Both stops reported tauri-driver and xvfb 'stopped', children [] and the session folder removed. ps found no yamt, Xvfb, tauri-driver, WebKitWebDriver or dbus-daemon left from this run. I removed /tmp/yamt-rel-0.7.8 ('No such file or directory' after). Screenshots are kept in /tmp/r78-*.png.",
      "pass": true
    }
  ],
  "environment": "Arch Linux 7.3.6, x64; rustc 1.99.0; node v26.14.0; pnpm 12.0.0. Private display :3 (Xvfb). Release binary from `cargo tauri build --bundles deb`. No mutation run. Owner-only checks: the macOS and Windows test runs and builds (CI only), and the macOS Dock start."
}
