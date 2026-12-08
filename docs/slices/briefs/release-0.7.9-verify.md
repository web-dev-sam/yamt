# Release 0.7.9 — final run before tagging

Board "Release 0.7.9" row 2. `main` is at the release commit "chore(release): 0.7.9" (`b5ee6646`): 0.7.8 plus the
`CHANGELOG.md` `## [0.7.9] - 2026-12-08` entry: the review-mode button spins (`aria-busy`) while the review order still
waits for discussions (plan #209 amendment). Version `0.7.9` (`Cargo.toml`, `Cargo.lock`), README naming the 0.7.9
files. **No mutation run** (VF7). Read-only recipes only (VF6); you fix nothing (VF1).

Environment: app-session names `r79-…`; scratch under `/tmp/yamt-rel-0.7.9/`; `--home /tmp/yamt-rel-0.7.9/home` on
every `start-app`. The owner's own yamt may be running: leave it alone; never `pkill`/`killall`. Everything on a private
display.

## Recipes

1. `just check` and `readmer check` (exit 0 each).
2. **Licences:** `scripts/third-party-licenses.sh && git diff --exit-code THIRD_PARTY_LICENSES.txt` (exit 0, no diff).
3. **Bundle:** `cargo tauri build --bundles deb`: `target/release/bundle/deb/yamt_0.7.9_amd64.deb` exists, its control
   Version is `0.7.9` and its `usr/share/applications/yamt.desktop` has `Exec=yamt --last-project` (read with
   `bsdtar`); `target/release/yamt --version` prints `yamt 0.7.9`.
4. **The release binary shows this release's change** (`--binary target/release/yamt`): seed a last project as
   `.omp/run/notes/MrReviewStartPickFinal.md` did (`--glab mr-review-mode --mr`, then `stop`), then
   `YAMT_LAUNCHER=1 start-app --name r79-l --last-project` with that note's slow discussions copy of the scenario: pick a
   person in review mode at once → the button spins and is `aria-busy="true"`, its words mention loading; once the
   answers land the person icon returns, `aria-busy="false"`, rows re-sorted. One `shot` of each. `stop`.
5. After `stop`: no yamt, Xvfb, driver or private bus from this run is left. Remove `/tmp/yamt-rel-0.7.9/`.

## Report

`gate`, `failures`, `smoke` per `skill://verification`; environment facts. Name what only the owner can check: the
macOS and Windows test runs and builds (CI only), the Dock start.
