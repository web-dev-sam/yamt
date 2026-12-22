# Release 0.7.10 — final run before tagging

Board "Release 0.7.10" row 2. `main` is at the release commit "chore(release): 0.7.10" (`685e1cbc`): 0.7.9 plus the
`CHANGELOG.md` `## [0.7.10] - 2026-12-22` entry: each merge-request row has a button copying its source branch name
(plan #211, request `docs/slices/request-mr-copy-branch.md`), and serde 1.0.230 (1.0.229 yanked). Version `0.7.10`
(`Cargo.toml`, `Cargo.lock`), README naming the 0.7.10 files. **No mutation run** (VF7). Read-only recipes only (VF6);
you fix nothing (VF1).

Environment: app-session names `r710-…`; scratch under `/tmp/yamt-rel-0.7.10/`; `--home /tmp/yamt-rel-0.7.10/home` on
every `start-app`. The owner's own yamt may be running: leave it alone; never `pkill`/`killall`. Everything on a private
display.

## Recipes

1. `just check` and `readmer check` (exit 0 each).
2. **Licences:** `scripts/third-party-licenses.sh && git diff --exit-code THIRD_PARTY_LICENSES.txt` (exit 0, no diff).
3. **Bundle:** `cargo tauri build --bundles deb`: `target/release/bundle/deb/yamt_0.7.10_amd64.deb` exists, its control
   Version is `0.7.10` and its `usr/share/applications/yamt.desktop` has `Exec=yamt --last-project` (read with
   `bsdtar`); `target/release/yamt --version` prints `yamt 0.7.10`.
4. **The release binary shows this release's change** (`--binary target/release/yamt`): as
   `.omp/run/notes/MrCopyBranchFinal.md` step C (`start-app --diff --dir <range repo> --glab merge-requests --mr`):
   the copy buttons on !12, !13 and the fork !8 copy `feature`, `snooze`, `deploy-previews` (wrapped `writeText` and
   `xclip -o -selection clipboard` on the private display), label `Copied <branch>` then back after ~2 s; the opener
   log gains no line. One `shot`. `stop`.
5. After `stop`: no yamt, Xvfb, driver or private bus from this run is left. Remove `/tmp/yamt-rel-0.7.10/`.

## Report

`gate`, `failures`, `smoke` per `skill://verification`; environment facts. Name what only the owner can check: the
macOS and Windows test runs and builds (CI only).
