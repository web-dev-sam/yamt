# MrCopyBranchFinal

Agent output (`agent://MrCopyBranchFinal`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-21T08-34-25-773Z_01a297bc-d96d-757b-8965-8fe0f3ad2402/MrCopyBranchFinal.md), collected 2026-12-21T09:13:12.243Z.

{
  "gate": "fail",
  "failures": [
    {
      "step": "A: just check → deny (fmt-check, clippy, test passed before it; bindings-check…hooks-test incl. map-check did NOT run)",
      "excerpt": "just check tail:\nadvisories FAILED, bans ok, licenses ok, sources ok\nerror: recipe `deny` failed on line 22 with exit code 1\n\nCause (read-only `cargo deny check --warn unmaintained advisories`):\nerror[yanked]: detected yanked crate (try `cargo update -p serde`)\n    ┌─ /home/wds/Projects/yamt/Cargo.lock:256:1\n256 │ serde 1.0.229 registry+https://github.com/rust-lang/crates.io-index  yanked version\nerror[yanked]: detected yanked crate (`cargo update -p serde_core` will most likely not work)\n    ┌─ Cargo.lock:258:1\n258 │ serde_core 1.0.229 … yanked version\n    ├ serde = 1.0.229 - serde_core = '=1.0.229'\nerror[yanked]: detected yanked crate (try `cargo update -p serde_derive`)\n\nCargo.lock last changed in b5ee6646 (not one of the feature commits); the failure is the upstream yank of serde 1.0.229, not this feature. Owner: whoever owns Cargo.lock / deps."
    }
  ],
  "smoke": [
    {
      "recipe": "B: just app-session start-fixture --name cbf --diff --mr list --open-mr --size 1280x800 — placement and hover (dark)",
      "observed": "Button is the sibling right after the meta <p>: prevText \"!640 · created 1 month ago · +12 −0 · 1 file\", then labels (screenshot /tmp/cbf-copied.png: copy icon after \"1 file\" and before the `backend` `+1` chips; the right-hand columns line up row to row). 40 buttons, aria-label e.g. \"Copy source branch name: 640-snooze-a-reminder\". On hover the DOM's text node read \"Copy source branch name: 638-keep-the-board-s-scroll-position-on-reload\" (/tmp/cbf-hover.png).",
      "pass": true
    },
    {
      "recipe": "B: click copies the row's branch, no page, Copied ~2 s (dark)",
      "observed": "writeText got [\"639-show-overdue-cards-in-red\",\"638-keep-the-board-s-scroll-position-on-reload\"]. After the click: label \"Copied 638-…\", check path \"M20 6L9 17l-5-5\"; ~1.5 s + read overhead later, back to \"Copy source branch name: …\" with the copy path. href unchanged (?diff&mr=list&open=mergeRequests); log filtered for fixture_page: []. Note: the leaf tooltip text right after the click still read \"Copy source…\" while aria-label said Copied.",
      "pass": true
    },
    {
      "recipe": "B: fork row copies bare name",
      "observed": "fixture FORK_AT=1 → row !639. Its click wrote exactly \"639-show-overdue-cards-in-red\" (no owner/project prefix).",
      "pass": true
    },
    {
      "recipe": "B: rejected writeText (dark)",
      "observed": "writeText replaced with one that throws. After clicking !637: label \"Copy failed\", class adds text-problem-error, color rgb(246, 107, 113); console logged \"[warn] mergeRequests.copy_branch_failed {}\". ~1.5 s later: label \"Copy source branch name: 637-move-the-card-menu-into-the-header\", color rgb(214, 212, 221). Shot /tmp/cbf-failed-dark.png.",
      "pass": true
    },
    {
      "recipe": "B: light theme (data-theme=\"light\" set on <html>)",
      "observed": "!636 click: w=[\"636-fix-the-week-view-on-sundays\"], label \"Copied 636-fix-the-week-view-on-sundays\", check path, colour rgb(0,0,0) (/tmp/cbf-copied-light.png). Rejected: label \"Copy failed\", colour rgb(229, 82, 48) (/tmp/cbf-failed-light.png). fixture_page log entries: 0. Session stopped: webdriver and vite stopped, folder removed.",
      "pass": true
    },
    {
      "recipe": "C: app-session start-app --name cbr --diff --dir /tmp/cbr-repo (range-repo.sh) --glab merge-requests --mr; debug build",
      "observed": "Rows: \"snooze || !13\", \"feature || !12\", \"reminder-settings || !11\", \"archive-finished-boards || !9\", \"deploy-previews || !8\". Clicks on !12, !13, !8 → wrapped writeText [\"feature\",\"snooze\",\"deploy-previews\"]; labels \"Copied feature\", \"Copied snooze\", \"Copied deploy-previews\". `DISPLAY=:3 xclip -o -selection clipboard` → \"deploy-previews\". opened.log: 0 lines before, 0 lines after. Shot /tmp/cbr-after.png. Stopped: tauri-driver and xvfb stopped.",
      "pass": true
    }
  ],
  "environment": "rustc 1.99.0 (b940084d7 2026-09-28), node v26.15.1, pnpm 12.0.0; HEAD 11efda81. WebKit MiniBrowser fixture and the Tauri debug build both ran on private displays (app on :3). The deny failure comes from crates.io yanking serde/serde_core/serde_derive 1.0.229 in Cargo.lock, so it does not depend on this patch."
}
