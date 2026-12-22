# Release0710Verify

Agent output (`agent://Release0710Verify`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-21T08-34-25-773Z_01a297bc-d96d-757b-8965-8fe0f3ad2402/Release0710Verify.md), collected 2026-12-22T08:22:19.771Z.

{
  "gate": "pass",
  "failures": [],
  "smoke": [
    {
      "recipe": "1. just check + readmer check",
      "observed": "`just check` ran once at HEAD 7e28598b (release commit 685e1cbc plus a docs commit), clean tree. Last lines: hooks-test `ℹ tests 18 ℹ pass 18 ℹ fail 0`, `EXIT 0` (86 s). `readmer check` → `readmer EXIT 0` with no other output.",
      "pass": true
    },
    {
      "recipe": "2. scripts/third-party-licenses.sh && git diff --exit-code THIRD_PARTY_LICENSES.txt",
      "observed": "`third-party-licenses: 357 Rust crates, 82 JS packages, 2 icon sets -> THIRD_PARTY_LICENSES.txt (745802 bytes)`; git diff printed nothing; `lic EXIT 0`.",
      "pass": true
    },
    {
      "recipe": "3. cargo tauri build --bundles deb",
      "observed": "`Finished 1 bundle at: …/target/release/bundle/deb/yamt_0.7.10_amd64.deb (7.27 MiB)`; read with bsdtar: control `Version: 0.7.10`; yamt.desktop `Exec=yamt --last-project`; `target/release/yamt --version` → `yamt 0.7.10`.",
      "pass": true
    },
    {
      "recipe": "4. start-app r710-c, --binary target/release/yamt, --diff --dir range repo --glab merge-requests --mr",
      "observed": "Private display :3, five copy buttons: snooze !13, feature !12, reminder-settings !11, archive-finished-boards !9, deploy-previews !8. Clicked !12, !13, !8. Wrapped writeText got [\"feature\",\"snooze\",\"deploy-previews\"]. xclip on :3 read feature, then snooze, then deploy-previews. Labels: Copied feature / Copied snooze / Copied deploy-previews. 2.5 s later all were back to `Copy source branch name: …`. opened.log never created (glab folder: calls.log, scenario). Shot: /tmp/r710-after.png.",
      "pass": true
    },
    {
      "recipe": "5. stop + leftovers + scratch removal",
      "observed": "stop: `tauri-driver … stopped`, `xvfb … stopped`, `children: []`, `folder: removed /tmp/yamt-app-session-r710-c-CHCEro`. Afterwards `ps` showed no yamt, Xvfb, tauri-driver, WebKitWebDriver or dbus-daemon process. Removed /tmp/yamt-rel-0.7.10 (ls: No such file or directory).",
      "pass": true
    }
  ],
  "environment": "rustc 1.99.0 (b940084d7 2026-09-28), node v26.15.1, pnpm 12.0.0; HEAD 7e28598b. No mutation run, per the brief. Only the owner can check the macOS and Windows tests and builds (CI only). The shot was copied to /tmp/r710-after.png before the scratch folder was removed."
}
