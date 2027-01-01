# MrActivitySmoke

Agent output (`agent://MrActivitySmoke`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-31T21-12-25-171Z_01a2cdf2-6753-73bc-b30e-c504e70edacf/MrActivitySmoke.md), collected 2027-01-01T00:03:01.639Z.

{
  "gate": "not-run",
  "failures": [
    {
      "step": "C. Real app on fake glab (mr-activity): activity batch asked in on-screen row order, scenario has no answer for it",
      "excerpt": "just app-session start-app --name actr --diff --dir /tmp/yamt-actr-repo.ii83 --glab mr-activity --mr --size 1280x800 (debug build from `cargo tauri build --debug --no-bundle` at f5ef306a; scratch repo, origin https://gitlab.example/taskboard/taskboard.git).\nRows on screen: !104,!105,!106,!107,!109,!108,!110. graphql-page-1.json lists iids 110,109,108,107,106,105,104.\ncalls.log: -F iids=[\"104\",\"105\",\"106\",\"107\",\"109\",\"108\",\"110\"]\nButton after picking Me with Last 365 days: \"Your activity, last 365 days. !104 was not read: glab failed: fake glab: the scenario has no answer graphql-activity-104-105-106-107-109-108-110.json. Refresh to try again.\" (icon text-problem-error)\nRows: dots on: (none) | slots=7 rows=7.\nThe scenario ships graphql-activity-110-109-108-107-106-105-104.json. So the app (asks in row order) and the scenario (page order) disagree, and no row showed a dot. That blocked the dot, hover-kinds, !107-failure, 1-week, comment-click/opened.log and anna-differs checks. Also no Review mode button showed on this page."
    }
  ],
  "smoke": [
    {
      "recipe": "B1 Off (dark): just app-session start-fixture --name actv --diff --mr list --open-mr --size 1280x800",
      "observed": "Filter-row buttons in order: …Label, Review mode, \"Show one person's activity\", All, Drafts, Ready. No filter was set, so Clear filters was not on screen. Hover tip: \"Show one person's activity\". slots=0 rows=40.",
      "pass": true
    },
    {
      "recipe": "B2 First pick (dark): menu order and narrowing",
      "observed": "Menu: Person / Me / Anna Berg / Ben Okafor / Chiara Rossi / Dmitri Volkov / Range / 1 week … 3 months / Last [10] days / Off. Typing \"an\" narrowed nothing and there is no search box: MergeRequestMenu only shows one above NARROW_FROM=8 choices, and this menu has 6 people.",
      "pass": true
    },
    {
      "recipe": "B2 Pick Anna Berg (dark)",
      "observed": "aria-busy=true with svg 'animate-spin' and \"…: 0/10/20/30 of 40 merge requests read\", then busy=false and \"Activity of Anna Berg, last week\". border-primary (pressed). Menu stays open. dots on !640,!636; 40 slots, all titles at x=81. Tip matches the label. Shots: menu-dark.png, list-dark.png.",
      "pass": true
    },
    {
      "recipe": "B3 Box (dark): pick Me, hover !640's dot",
      "observed": "Sam Weller, last week; 3 commits; 12 commits 'and 2 more'; Commented on src/board/card.ts:12 (first lines shown); Replied on Overview; Resolved a thread; Approved; Revoked approval; Requested changes; Marked as ready; Marked as draft; Edited the title; Edited the description; Requested review from @anna; Assigned to @ben; Labels: added ui; removed bug. 15 entries, one icon each. Age tip '31.12.2026, 06:55'. Comment click logs mergeRequests.fixture_page for 640#note_8001. Shots: box-dark.png, box-dark-scrolled.png.",
      "pass": true
    },
    {
      "recipe": "B4 Ranges (dark)",
      "observed": "2 weeks: dots on !640,!639,!638,!637,!635. Last 3 days: !640,!637, so !635 has none. 3 months: adds !636,!631,!630, so !629 has none. Back to 1 week: !640,!639,!637,!635.",
      "pass": true
    },
    {
      "recipe": "B5 Failure (dark)",
      "observed": "Dmitri: \"Activity of Dmitri Volkov, last week. !640 was not read: glab failed: glab: Timeout on MergeRequest.iid. Refresh to try again.\" icon text-problem-error rgb(246,107,113). Me again: dots back.",
      "pass": true
    },
    {
      "recipe": "B6 Clear filters (dark)",
      "observed": "Reviewer Anna: 8 rows, none with a dot in 1 week, which is expected. Clear filters: activity still on, dots !640,!639,!637,!635. No fixture_activity line was logged on the filter change or on Clear, because every row had been asked before.",
      "pass": true
    },
    {
      "recipe": "B7 Reload (dark)",
      "observed": "After reload: \"Your activity, last week\", dots !640,!639,!637,!635.",
      "pass": true
    },
    {
      "recipe": "B8 Off (dark)",
      "observed": "Off: slots=0, label \"Show one person's activity\". After reload: still off.",
      "pass": true
    },
    {
      "recipe": "B light (Settings > yamt Light): steps 1–5, 8",
      "observed": "color-scheme light. Same results: Anna busy with spin, then dots !640,!636; Me dots !640,!639,!637,!635; box has 15 entries, tip '31.12.2026, 06:59'; 2 weeks adds !638; Dmitri error in rgb(229,82,48); Off gives slots=0. Shots: menu-light.png, list-light.png, box-light.png, box-light-scrolled.png. At 800 px the menu cuts 'Off' at its bottom edge, so it scrolls.",
      "pass": true
    },
    {
      "recipe": "just app-session stop --name actv",
      "observed": "stopped: webdriver and vite stopped, folder removed",
      "pass": true
    },
    {
      "recipe": "C. start-app --glab mr-activity --mr: sam, Last 365 days",
      "observed": "Picking Me with 1 week or Last 365 days gives the error \"!104 was not read: glab failed: fake glab: the scenario has no answer graphql-activity-104-105-106-107-109-108-110.json\". No dots on the 7 rows, so the hover box, the comment click and opened.log could not be checked.",
      "pass": false
    },
    {
      "recipe": "C. Refresh and anna calls",
      "observed": "Refresh: a second MergeRequestActivity call with the same iids. Anna: a third call, which failed the same way. The query has no username argument. Dots could not be compared because none showed.",
      "pass": false
    },
    {
      "recipe": "just app-session stop --name actr",
      "observed": "stopped: tauri-driver and xvfb stopped, folder removed",
      "pass": true
    }
  ],
  "environment": "main f5ef306a; rustc 1.99.0; node v26.15.1; pnpm 12.0.0; MiniBrowser through just webdriver on a private display; debug app built with `cargo tauri build --debug --no-bundle`, run under xvfb :3. Step A skipped as the task asked."
}
