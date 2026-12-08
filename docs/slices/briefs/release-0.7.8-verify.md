# Release 0.7.8 — final run before tagging

Board "Release 0.7.8" row 2. `main` is at the release commit "chore(release): 0.7.8" (`47863185`): 0.7.7 plus the
`CHANGELOG.md` `## [0.7.8] - 2026-12-08` entries: Dock / app-menu start opening the last project's merge requests
(`--last-project`, plan #210), the Settings "AI agent" switch replacing `--ai`/`YAMT_AI`, the macOS login-shell `PATH`,
review mode setting only the order, its words on the review-mode button, the Discussions button in the title row
(plan #209). Version `0.7.8` (`Cargo.toml`, `Cargo.lock`), README naming the 0.7.8 files. **No mutation run** (VF7).
Read-only recipes only (VF6); you fix nothing (VF1).

Environment: app-session names `r78-…`; scratch under `/tmp/yamt-rel-0.7.8/`; `--home /tmp/yamt-rel-0.7.8/home` on
every `start-app`. The owner's own yamt may be running: leave it alone; never `pkill`/`killall`. Everything on a private
display.

## Recipes

1. `just check` and `readmer check` (exit 0 each).
2. **Licences:** `scripts/third-party-licenses.sh && git diff --exit-code THIRD_PARTY_LICENSES.txt` (exit 0, no diff).
3. **Bundle:** `cargo tauri build --bundles deb`: `target/release/bundle/deb/yamt_0.7.8_amd64.deb` exists, its control
   Version is `0.7.8` and its `usr/share/applications/yamt.desktop` has `Exec=yamt --last-project` (read with
   `bsdtar`); `target/release/yamt --version` prints `yamt 0.7.8`; `target/release/yamt --ai` exits 2 with `unknown
   argument --ai`.
4. **The release binary shows this release's changes** (`--binary target/release/yamt`):
   - `scripts/mr-conflict-repo.sh /tmp/yamt-rel-0.7.8/rc`; `start-app --name r78-c --diff --dir /tmp/yamt-rel-0.7.8/rc
     --glab mr-conflicts --mr`: set Draft "Drafts", pick a reviewer in review mode → Draft still "Drafts", Reviewer
     untouched, the button's label is the order's words; the Discussions button right of the title. Settings → "AI agent"
     On. `stop`.
   - `start-app --name r78-l --last-project --glab mr-conflicts`: the merge-request page of `rc` opens on its own;
     Settings → "AI agent" still On. `stop`. One `shot` of each.
5. After `stop`: no yamt, Xvfb, driver or private bus from this run is left. Remove `/tmp/yamt-rel-0.7.8/`.

## Report

`gate`, `failures`, `smoke` per `skill://verification`; environment facts. Name what only the owner can check: the
macOS and Windows test runs and builds (CI only), the Dock start.
