# Release 0.8.0 — final run before tagging

Board "Release 0.8.0" row 2. `main` is at the release commit "chore(release): 0.8.0": 0.7.10 plus the `CHANGELOG.md`
`## [0.8.0] - 2027-01-01` entry: one person's recent activity as a yellow dot per merge-request row, with a hover
timeline (plan #212, request `docs/slices/request-mr-activity.md`), and field-offset 0.3.8 (0.3.6 yanked). Version
`0.8.0` (`Cargo.toml`, `Cargo.lock`), README naming the 0.8.0 files. **No mutation run** (VF7). Read-only recipes only
(VF6); you fix nothing (VF1).

Environment: app-session names `r080-…`; scratch under `/tmp/yamt-rel-0.8.0/`; `--home /tmp/yamt-rel-0.8.0/home` on
every `start-app`. The owner's own yamt may be running: leave it alone; never `pkill`/`killall`. Everything on a private
display.

## Recipes

1. `just check` and `readmer check` (exit 0 each).
2. **Licences:** `scripts/third-party-licenses.sh && git diff --exit-code THIRD_PARTY_LICENSES.txt` (exit 0, no diff).
3. **Bundle:** `cargo tauri build --bundles deb`: `target/release/bundle/deb/yamt_0.8.0_amd64.deb` exists, its control
   Version is `0.8.0` and its `usr/share/applications/yamt.desktop` has `Exec=yamt --last-project` (read with
   `bsdtar`); `target/release/yamt --version` prints `yamt 0.8.0`.
4. **The release binary shows this release's change** (`--binary target/release/yamt`): as
   `docs/slices/briefs/mr-activity-verify.md` step C (`start-app --diff --dir <scratch repo with a gitlab remote>
   --glab mr-activity --mr`): pick sam with "Last 365 days": dots on the rows `tests/glab/README.md`'s `mr-activity/`
   bullet names; hover one: its timeline, newest on top; !107's failure names it in the button. One `shot`. `stop`.
5. After `stop`: no yamt, Xvfb, driver or private bus from this run is left. Remove `/tmp/yamt-rel-0.8.0/`.

## Report

`gate`, `failures`, `smoke` per `skill://verification`; environment facts. Name what only the owner can check: the
macOS and Windows test runs and builds (CI only).
