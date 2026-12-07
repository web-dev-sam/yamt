# Release077Verify

Agent output (`agent://Release077Verify`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-07T11-28-34-760Z_01a25043-41c8-70d7-9791-3f127c29f649/Release077Verify.md), collected 2026-12-07T20:11:53.160Z.

{
  "gate": "pass",
  "failures": [],
  "smoke": [
    {
      "recipe": "1. just check + readmer check",
      "observed": "HEAD 547eb3c8 (docs: release 0.7.7 board, verify brief) on e78c6bf1 chore(release): 0.7.7. `just check` EXIT 0. Its last stage, hooks-test, printed `ℹ tests 18 ℹ pass 18 ℹ fail 0`. `readmer check` → READMER 0.",
      "pass": true
    },
    {
      "recipe": "2. scripts/third-party-licenses.sh && git diff --exit-code THIRD_PARTY_LICENSES.txt",
      "observed": "`third-party-licenses: 357 Rust crates, 82 JS packages, 2 icon sets -> THIRD_PARTY_LICENSES.txt (745802 bytes)`. git diff --exit-code printed nothing; LIC 0.",
      "pass": true
    },
    {
      "recipe": "3. cargo tauri build --bundles deb; control Version; target/release/yamt --version",
      "observed": "BUILD 0. `Finished 1 bundle at: .../target/release/bundle/deb/yamt_0.7.7_amd64.deb (7.24 MiB)`. File is 7587292 bytes. The control file read with bsdtar shows `Version: 0.7.7`. `target/release/yamt --version` → `yamt 0.7.7`.",
      "pass": true
    },
    {
      "recipe": "4a. Conflict counts: local-conflicts-repo.sh cc; start-app r77-cc --binary target/release/yamt --diff --dir cc --glab local-conflicts --mr",
      "observed": "Log: `local conflict check summary=10 rows: 6 merges, 3 refs fetched, 0 remembered, 1 moving, 1 kept`. !40 icon aria-label: \"Has conflicts\\nTo resolve: 1 line added, 1 removed, 16 conflict lines\\n9 conflicting files:\\nassets/logo.bin\\nsrc/board/card.ts\\nsrc/many/f1.ts\\nsrc/many/f2.ts\\nsrc/many/f3.ts\\nand 4 more\\n1 file not counted: not text\", matching tests/glab/README.md. A page shot shows the same text as a hover card below the icon. Stopped.",
      "pass": true
    },
    {
      "recipe": "4b. Clear filters (mr-conflicts, r77-rc)",
      "observed": "Typed \"Card\" into Search merge requests and pressed Drafts: input \"Card\", pressed=Drafts, \"0 of 11 merge requests\". After Clear filters: input \"\", pressed=All, \"11 of 11 merge requests\".",
      "pass": true
    },
    {
      "recipe": "4b. Resolve toasts: refusal (!29) and success (!23), timed with a MutationObserver",
      "observed": "!29 refusal: `[370,\"!29 Merged already  feature/merged already contains main: there is nothing to merge. @x1140,y923,w448\"],[5360,\"\"]`, 4.99 s; the shot showed it bottom right with an × button. !23 success: `[562,\"!23 Swimlanes  main merges into feature/clean without conflicts after all; check and commit it in the new window.\"],[2554,\"\"]`, 1.99 s; a second window opened and MERGE_HEAD was created. The other Resolve buttons were disabled during that merge (by design), so the refusal was taken in a fresh session. Merges were cleared with `git merge --abort`.",
      "pass": true
    },
    {
      "recipe": "5. Cleanup after stop",
      "observed": "Both stops reported tauri-driver and xvfb stopped; r77-rc also stopped its yamt child, and each session folder was removed. `ps` then showed no release yamt, Xvfb, tauri-driver, WebKitWebDriver or yamt dbus process. /tmp/yamt-app-session-r77-* is gone and /tmp/yamt-rel-0.7.7 was removed, screenshots included. `git status --short` is empty.",
      "pass": true
    }
  ],
  "environment": "Linux x64 (Arch 7.3.6). rustc 1.99.0 (b940084d7 2026-09-28), node v26.14.0, pnpm 12.0.0. Tests ran on private Xvfb display :3 via `just app-session`; the release binary was used with --home /tmp/yamt-rel-0.7.7/home. No mutation run (VF7). Only the owner can check, via CI: the macOS and Windows test runs and builds."
}
