# Release 0.7.7 — final run before tagging

Board "Release 0.7.7" row 2. `main` is at the release commit "chore(release): 0.7.7" (`e78c6bf1`): 0.7.6 plus the
`CHANGELOG.md` `## [0.7.7] - 2026-12-07` entries — the conflict icon's hover counts (plan #208), Clear filters emptying
the search and the merge-request page's toasts (plan #207, success 2 s, refusal 5 s), and serde_json 1.0.157 (two
RustSec advisories). Version `0.7.7` (`Cargo.toml`, `Cargo.lock`), README naming the 0.7.7 files. **No mutation run**
(VF7). Read-only recipes only (VF6); you fix nothing (VF1).

Environment: app-session names `r77-…`; scratch under `/tmp/yamt-rel-0.7.7/`; `--home /tmp/yamt-rel-0.7.7/home` on
every `start-app`. The owner's own yamt may be running: leave it alone; never `pkill`/`killall`. Everything on a private
display.

## Recipes

1. `just check` and `readmer check` (exit 0 each).
2. **Licences:** `scripts/third-party-licenses.sh && git diff --exit-code THIRD_PARTY_LICENSES.txt` (exit 0, no diff).
3. **Bundle:** `cargo tauri build --bundles deb`: `target/release/bundle/deb/yamt_0.7.7_amd64.deb` exists, its control
   Version is `0.7.7` (read with `bsdtar`), and `target/release/yamt --version` prints `yamt 0.7.7`.
4. **The release binary shows this release's changes** (`--binary target/release/yamt`):
   - Conflict counts: `scripts/local-conflicts-repo.sh /tmp/yamt-rel-0.7.7/cc`; `start-app --name r77-cc --diff --dir
     /tmp/yamt-rel-0.7.7/cc --glab local-conflicts --mr`; once the log's local-check line is written, `read` !40's
     conflict icon label (counts, paths, "and 4 more", "1 file not counted: not text", as `tests/glab/README.md`).
     One `shot` of the hover. `stop`.
   - Toasts and Clear filters: `scripts/mr-conflict-repo.sh /tmp/yamt-rel-0.7.7/rc` with `--glab mr-conflicts`:
     type a search text and set a filter, Clear filters empties both; a Resolve that git refuses or that starts (the
     scenario's rows) shows its message as a bottom-right toast that closes by itself (about 5 s for a refusal, 2 s
     for a success). `stop`; leave no merge in progress (`git -C … merge --abort` in the scratch repo only if Resolve
     started one).
5. After `stop`: no yamt, Xvfb, driver or private bus from this run is left. Remove `/tmp/yamt-rel-0.7.7/`.

## Report

`gate`, `failures`, `smoke` per `skill://verification`; environment facts. Name what only the owner can check: the
macOS and Windows test runs and builds (CI only).
