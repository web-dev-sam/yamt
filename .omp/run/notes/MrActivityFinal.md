# MrActivityFinal

Agent output (`agent://MrActivityFinal`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-31T21-12-25-171Z_01a2cdf2-6753-73bc-b30e-c504e70edacf/MrActivityFinal.md), collected 2027-01-01T00:31:05.702Z.

{
  "gate": "fail",
  "failures": [
    {
      "step": "A. just check → recipe `deny` (cargo deny: advisories FAILED). fmt-check, clippy and test passed first; the recipes after deny did not run",
      "excerpt": "error[yanked]: detected yanked crate (try `cargo update -p field-offset`)\n   ┌─ /home/wds/Projects/yamt/Cargo.lock:81:1\n81 │ field-offset 0.3.6 registry+https://github.com/rust-lang/crates.io-index\n   │ ━━━━ yanked version\n   ├ field-offset v0.3.6\n     └── gtk v0.18.2 ── muda/tao/tauri/webkit2gtk/wry ── yamt-app v0.7.10\n(warnings only: RUSTSEC-2024-0370 proc-macro-error unmaintained, RUSTSEC-2024-0436 paste unmaintained)\nadvisories FAILED, bans ok, licenses ok, sources ok\nerror: recipe `deny` failed on line 22 with exit code 1\n[took 40.71s]. Cause: a crates.io yank in a transitive tauri→gtk dependency. The activity feature did not cause it. Full log: /tmp/actv-check.log"
    }
  ],
  "smoke": [
    {
      "recipe": "B1 Off (dark): start-fixture --name actv --diff --mr list --open-mr --size 1280x800",
      "observed": "Filter row in order: Assignee | Reviewer | Label | [review-mode icon] | activity icon | All/Drafts/Ready. Clear filters is shown only while a filter is set. The tooltip reads \"Show one person's activity\". All 40 rows have no slot (avatar at x=17). hasFocus true.",
      "pass": true
    },
    {
      "recipe": "B2 First pick (dark; light gave the same)",
      "observed": "Menu: Me, Anna Berg, Ben Okafor, Chiara Rossi, Dmitri Volkov; 1 week…3 months; 'Last [10] days'; Off. Typing did not narrow: 5 people is below NARROW_FROM=8. Picking Anna: border-primary; the tooltip reads \"Activity of Anna Berg, last week\"; the menu stays open. Dots on !640 and !636 only; all avatars at x=45. aria-busy=true with a spinner was observed while reading ('…: 10 of 40 merge requests read').",
      "pass": true
    },
    {
      "recipe": "B3 The box (dark and light, Me)",
      "observed": "!640's dot: 'Sam Weller / last week', 15 entries, each with an icon: 3 commits; 12 commits (…'and 2 more'); Commented on src/board/card.ts:12 'Could the snooze keep its time?…'; Replied on Overview; Resolved a thread; Approved; Revoked approval; Requested changes; ready; draft; title; description; review from @anna; Assigned @ben; Labels added ui removed bug. Age hover '31.12.2026, 13:22'. Comment click logs `[info] mergeRequests.fixture_page {page: \".../merge_requests/640#note_8001\"}`.",
      "pass": true
    },
    {
      "recipe": "B4 Ranges incl. keyboard path (dark and light)",
      "observed": "2 weeks: !638 gained a dot. Keyboard: Enter opens the menu on 'Me', 12×ArrowDown reaches 'Last days', '3' puts 3 in the days input, Enter gives 'Your activity, last 3 days'. Dots !640 !637, so !637 has one and !635 has none. 3 months: dots …!631 !630, so !630 has one and !629 has none. 1 week: 'Your activity, last week'. Side note (dark): the cached !639 entry (week−1min before the read) aged out of 1 week after a few minutes. This is how the fixture behaves and is outside the brief.",
      "pass": true
    },
    {
      "recipe": "B5 Failure (dark and light)",
      "observed": "Picking Dmitri sets the icon to text-problem-error. Tooltip exactly \"Activity of Dmitri Volkov, last week. !640 was not read: glab failed: glab: Timeout on MergeRequest.iid.\", so the advice is not doubled. Picking Me again brings back dots !640 !639 !637 !635.",
      "pass": true
    },
    {
      "recipe": "B6 Clear filters (dark and light)",
      "observed": "Reviewer=Anna Berg shows 8 rows with slots. No new fixture_activity lines (17→17 dark, 8→8 light): every row was asked already. Clear filters: still 'Your activity, last week'; dots !640 !639 !637 !635 plus 36 empty slots; no new asks.",
      "pass": true
    },
    {
      "recipe": "B7 Reload (dark and light)",
      "observed": "After reload: 'Your activity, last week' with dots !640 !639 !637 !635. Dark, also with 2 weeks: after reload 'Your activity, last 2 weeks' with dots !640 !639 !638 !637 !635.",
      "pass": true
    },
    {
      "recipe": "B8 Off (dark and light)",
      "observed": "Off (menuitem) gives the label \"Show one person's activity\" and every row noslot@x17. After reload still no slot and no border. Session stopped (vite, webdriver).",
      "pass": true
    },
    {
      "recipe": "B screenshots (WebDriver page, overwritten)",
      "observed": ".omp/run/shots/mr-activity/menu-dark.png, list-dark.png, box-dark.png, box-dark-scrolled.png, menu-light.png, list-light.png, box-light.png, box-light-scrolled.png",
      "pass": true
    },
    {
      "recipe": "C1 Real app: start-app --name actr --diff --dir /tmp/actv-repo --glab mr-activity --mr; Me (sam), Last 365 days",
      "observed": "Before the run: cargo tauri build --debug --no-bundle (exit 0). The repo is a scratch one with origin gitlab.example/taskboard/taskboard. Label \"Your activity, last 365 days. !107 was not read: glab failed: GitLab sent no merge request !107.\", icon error-coloured. Dots !110 !109 !108 !105, none on !107 !106 !104. This matches the README.",
      "pass": true
    },
    {
      "recipe": "C2 Hover kinds",
      "observed": "!110 'Sam Doe': Resolved a thread on Overview; Labels removed bug / added frontend, ui; Replied on src/board/card.ts:12; Edited the description; Assigned to @sam; Requested review from @anna and @ben; Marked as ready; Added 2 commits; Opened the merge request. !109: Replied; Requested changes; Revoked approval; Approved; Commented on src/board/search.ts:3. !108: Added 4 commits 'Escape <b> in label names'; Edited title; draft; Commented on Overview. !105: Commented on src/swimlanes.ts:20.",
      "pass": true
    },
    {
      "recipe": "C3 365 days → 1 week adds no dot",
      "observed": "1 week: only !110 has a dot, so no dot was added. Back to 365: !110 !109 !108 !105.",
      "pass": true
    },
    {
      "recipe": "C4 Comment click → fake opener",
      "observed": "opened.log: `argv: https://gitlab.example/taskboard/taskboard/-/merge_requests/109#note_10906`",
      "pass": true
    },
    {
      "recipe": "C5 Refresh rereads activity",
      "observed": "MergeRequestActivity calls went 2→4: -F iids=[\"110\",\"109\",\"108\",\"107\",\"106\",\"105\",\"104\"] -F first=7, then -F iids=[\"109\"] -F first=1. Dots unchanged.",
      "pass": true
    },
    {
      "recipe": "C6 Pick anna",
      "observed": "2 new MergeRequestActivity calls. Label 'Activity of Anna Berg, last 365 days. !107 was not read…'. Dots !110 !109 !106 !104, not sam's. Boxes: Approved / Labels added ux; Commented on Overview; Edited description / Commented on src/colours.ts:8. Session stopped (tauri-driver, xvfb).",
      "pass": true
    }
  ],
  "environment": "main 781efb9c. rustc 1.99.0 (b940084d7 2026-09-28), node v26.15.1, pnpm 12.0.0. Fixture: MiniBrowser through just webdriver on a private display. Real app: target/debug/yamt rebuilt, xvfb :3. The deny failure comes from a crates.io yank (field-offset 0.3.6), which depends on network state."
}
