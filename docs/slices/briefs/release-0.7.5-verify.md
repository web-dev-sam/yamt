# Release 0.7.5 — final run before tagging

Board "Release 0.7.5" row 2. `main` is at the release commit "chore(release): 0.7.5" (`7656b9c2`): 0.7.4 plus the
`CHANGELOG.md` `## [0.7.5] - 2026-12-01` entries — the diff windows' two columns resizable and remembered (plan #203),
and Shift typed in a text field reaching only that field's box (plan #202). Version `0.7.5` (`Cargo.toml`,
`Cargo.lock`), README naming the 0.7.5 files. **No mutation run** (VF7). Read-only recipes only (VF6); you fix nothing
(VF1).

Environment: app-session names `r75-…`; scratch under `/tmp/yamt-rel-0.7.5/`; `--home /tmp/yamt-rel-0.7.5/home` on
every `start-app`. The owner's own yamt may be running: leave it alone; never `pkill`/`killall`. Everything on a private
display.

## Recipes

1. `just check` and `readmer check` (exit 0 each).
2. **Licences:** `scripts/third-party-licenses.sh && git diff --exit-code THIRD_PARTY_LICENSES.txt` (exit 0, no diff).
3. **Bundle:** `cargo tauri build --bundles deb`: `target/release/bundle/deb/yamt_0.7.5_amd64.deb` exists, its control
   Version is `0.7.5` (read with `bsdtar`), and `target/release/yamt --version` prints `yamt 0.7.5`.
4. **The release binary shows this release's changes** (`--binary target/release/yamt`):
   - Columns: `scripts/range-repo.sh` repo, `start-app --name r75-dc --range main...feature --repo …`: on a
     two-column file drag "Left and Right widths" +150 (in the viewport) → left column +150 px, strip width
     unchanged; `stop`, start again with the same home → same widths; double-click → equal columns. One `shot`.
     `stop`.
   - Shift in a text field: same repo, open a new comment box and type a capital letter with real WebDriver key
     actions (`\uE008` held): the box typed in shows Send while Shift is held; the folder counts in tree view stay
     hidden. One `shot`. `stop`.
5. After `stop`: no yamt, Xvfb, driver or private bus from this run is left. Remove `/tmp/yamt-rel-0.7.5/`.

## Report

`gate`, `failures`, `smoke` per `skill://verification`; environment facts. Name what only the owner can check: the
macOS and Windows test runs and builds (CI only).
