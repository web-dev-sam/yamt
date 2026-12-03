# Release 0.7.6 — final run before tagging

Board "Release 0.7.6" row 2. `main` is at the release commit "chore(release): 0.7.6" (`39856262`): 0.7.5 plus the
`CHANGELOG.md` `## [0.7.6] - 2026-12-03` entries — the diff window's ⋮ "Copy unreviewed paths" (plan #204), and
`yamt '--diff=!<iid>'` / `yamt --mr=<iid>` opening a merge request's changes window, with `--unreviewed` printing its
files not yet reviewed (plan #205, #206). Version `0.7.6` (`Cargo.toml`, `Cargo.lock`), README naming the 0.7.6 files.
**No mutation run** (VF7). Read-only recipes only (VF6); you fix nothing (VF1).

Environment: app-session names `r76-…`; scratch under `/tmp/yamt-rel-0.7.6/`; `--home /tmp/yamt-rel-0.7.6/home` on
every `start-app`. The owner's own yamt may be running: leave it alone; never `pkill`/`killall`. Everything on a private
display.

## Recipes

1. `just check` and `readmer check` (exit 0 each).
2. **Licences:** `scripts/third-party-licenses.sh && git diff --exit-code THIRD_PARTY_LICENSES.txt` (exit 0, no diff).
3. **Bundle:** `cargo tauri build --bundles deb`: `target/release/bundle/deb/yamt_0.7.6_amd64.deb` exists, its control
   Version is `0.7.6` (read with `bsdtar`), and `target/release/yamt --version` prints `yamt 0.7.6`.
4. **The release binary shows this release's changes** (`--binary target/release/yamt`; `rr` from
   `scripts/range-repo.sh /tmp/yamt-rel-0.7.6/rr`; fake GitLab: `PATH=$PWD/scripts/fake-glab:$PATH
   YAMT_FAKE_GLAB=$PWD/tests/glab/merge-requests HOME=/tmp/yamt-rel-0.7.6/home`):
   - Window from a merge request number: `start-app --name r76-mr --range '!12' --repo "$rr" --glab merge-requests`:
     heading `!12 Reminders before a card is due`, `feature → main`; mark the first two files Reviewed; the ⋮ menu's
     "Copy unreviewed paths" copies the other 11 paths (capture the text). One `shot`. `stop`.
   - Terminal: `target/release/yamt --mr=12 --unreviewed --repo "$rr"` under the fake GitLab → those 11 paths, each
     line ending in a newline, exit 0, stderr empty; byte-equal to the copied text plus one newline. `'--diff=!99'
     --unreviewed` → one `yamt:` line, exit 2, stdout empty.
5. After `stop`: no yamt, Xvfb, driver or private bus from this run is left. Remove `/tmp/yamt-rel-0.7.6/`.

## Report

`gate`, `failures`, `smoke` per `skill://verification`; environment facts. Name what only the owner can check: the
macOS and Windows test runs and builds (CI only).
