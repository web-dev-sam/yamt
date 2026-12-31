# MrActivityWindow

Agent output (`agent://MrActivityWindow`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-31T21-12-25-171Z_01a2cdf2-6753-73bc-b30e-c504e70edacf/MrActivityWindow.md), collected 2026-12-31T23:52:40.445Z.

{
  "summary": "The merge-request filter row now has an activity button (Lucide `activity`): Person, Range, \"Last [N] days\" and Off, with on, spinning and error looks. While on, each row starts with a w-4 slot; rows with entries in range get a static yellow dot. Hovering it opens a newest-first timeline with per-kind icons, ages with the exact time, excerpts, commit titles and comment/resolve page buttons. `--color-activity` exists in all ten theme blocks, and the `activity-contrast` rule checks it is ≥3:1 over the panel (RK86).",
  "files_changed": [
    "frontend/src/ui/MergeRequestActivityMenu.vue",
    "frontend/src/ui/MergeRequestActivityDot.vue",
    "frontend/src/ui/MergeRequestActivityEntry.vue",
    "frontend/src/ui/mergeRequestActivityText.ts",
    "frontend/src/ui/mergeRequestActivityText.test.ts",
    "frontend/src/ui/MergeRequestsPage.test.ts",
    "frontend/src/ui/MergeRequestRow.vue",
    "frontend/src/ui/MergeRequestsView.vue",
    "frontend/src/ui/AGENTS.md",
    "frontend/src/style.css",
    "frontend/src/themes/light.css",
    "frontend/src/themes/webstorm-dark.css",
    "frontend/src/themes/webstorm-light.css",
    "frontend/src/themes/vscode-dark.css",
    "frontend/src/themes/vscode-light.css",
    "frontend/src/themes/zed-dark.css",
    "frontend/src/themes/zed-light.css",
    "frontend/src/themes/atom-dark.css",
    "frontend/src/themes/atom-light.css",
    "frontend/scripts/contrast.ts",
    "frontend/scripts/themes.ts",
    "frontend/scripts/themes.test.ts",
    ".omp/run/shots/mr-activity/menu-dark.png",
    ".omp/run/shots/mr-activity/menu-light.png",
    ".omp/run/shots/mr-activity/list-dark.png",
    ".omp/run/shots/mr-activity/list-light.png",
    ".omp/run/shots/mr-activity/box-dark.png",
    ".omp/run/shots/mr-activity/box-light.png",
    ".omp/run/shots/mr-activity/box-dark-scrolled.png",
    ".omp/run/shots/mr-activity/box-light-scrolled.png"
  ],
  "tests_added": [
    {
      "name": "themes activity_below_three_to_one_over_the_panel_is_reported (RK86)",
      "proves": "#ecc32c over #ffffff reports activity-contrast 1.6:1 at its file and line; 10:1 and 3.03:1 pass"
    },
    {
      "name": "themes activity_needs_three_to_one_where_an_ansi_colour_needs_four_and_a_half",
      "proves": "3.0007:1 passes and 2.99:1 is reported for activity, while an ansi colour at 3.0:1 is reported: each token keeps its own minimum"
    },
    {
      "name": "themes an_activity_colour_with_alpha_is_a_bad_value",
      "proves": "#e5bf0080 is bad-value, so no activity colour goes unmeasured"
    },
    {
      "name": "words every_listed_range_…, one_day_reads_last_24_hours_…, the_button_names_…, while_reading_…",
      "proves": "menu and tooltip words for all 7 ranges, 1/10/365 days, both person forms, loading counts singular and plural"
    },
    {
      "name": "words a_failed_row_is_named_…, a_refused_row_says_what_glab_said",
      "proves": "refused → glabRefusalText, failed → problemText step activity; the !iid sentence ends in exactly one full stop"
    },
    {
      "name": "words every_kind_has_its_words, the_dot_names_…, the_box_header_names_…, commits_past_…",
      "proves": "all 15 kinds incl. both comment roles and the label forms; dot label; header name for a person and for Me with/without a picture"
    },
    {
      "name": "page picking_anna_shows_her_week_on_640_and_636_only, switching_to_two_weeks_adds_633",
      "proves": "anna 1 week: dots only on 640 and 636, tooltip words and border-primary; 2 weeks adds 633"
    },
    {
      "name": "page each_person_and_range_shows_the_rows_inside_it",
      "proves": "sam 1w has 639 and not 638; 3 days has 637 and not 635; 3 months has 630 and not 629; chiara 1 week has no dot"
    },
    {
      "name": "page rows_without_a_dot_keep_an_empty_slot_…, the_activity_button_sits_after_review_mode_…, …spins_while_rows_are_read",
      "proves": "one slot per row before the picture while on, none while Off; placed after review mode and before Clear filters; aria-busy and spinner while loading"
    },
    {
      "name": "page a_failed_row_turns_the_activity_button_to_the_error_colour_naming_it",
      "proves": "dmitri: tooltip and aria-label name !640 and why, plus text-problem-error"
    },
    {
      "name": "page clear_filters_keeps_the_dots_and_a_reload_restores_the_choice",
      "proves": "Clear filters keeps anna's dots; a new store over the same storage restores anna and her dots"
    },
    {
      "name": "page the_activity_box_shows_the_header_…, an_activity_comment_or_resolve_with_a_page_is_a_button_…",
      "proves": "header (picture, Sam Weller, last week), entries newest first with words, ages, exact time, excerpt and 'and 2 more'; paged comment/resolve render as buttons, approved does not"
    }
  ],
  "smoke_evidence": [
    {
      "command": "pnpm -C frontend typecheck; lint; fmt:check; test",
      "observed": "TC=0 LINT=0 FMT=0; Test Files 326 passed (326), Tests 5038 passed (5038); scripts/fences.ts=0, check-sfc-order=0"
    },
    {
      "command": "vitest scripts/themes.test.ts scripts/palette.test.ts (in pnpm test)",
      "observed": "Tests 40 passed (40), including the real tree having no violations with the ten new tokens"
    },
    {
      "command": "just app-session start-fixture --name act --diff --mr list --open-mr --size 1280x800; click 'Show one person's activity'; pick ABAnna Berg",
      "observed": "while loading: 'Activity of Anna Berg, last week: 10 of 40 merge requests read busy=true spin=true'; then 'Activity of Anna Berg, last week | primary=true | menu open=true | dots=!640,!636'"
    },
    {
      "command": "pick SWMe, then 2 weeks, then 3 months; type 0 then 3 in the days field, ArrowUp, ArrowDown, Enter",
      "observed": "Your activity, last week dots=!640,!639,!637,!635; 2 weeks adds !638; 3 months adds !630 (no !629); field: aria-invalid true at 0; ArrowUp gives 4 and focus stays on INPUT; 'Your activity, last 3 days | dots=!640,!637 | open=true'"
    },
    {
      "command": "hover 640's dot (sam, 1 week); hover its 12-hours-ago age; click 'Commented on src/board/card.ts:12'",
      "observed": "header 'Sam Weller last week'; 15 entries newest first: Added 3 commits 6 hours ago … Labels: added ui; removed bug 3 days ago; tooltip '31.12.2026, 12:45'; console '[info] mergeRequests.fixture_page {page: …/merge_requests/640#note_8001}'"
    },
    {
      "command": "pick DVDmitri Volkov; pick Anna; Off",
      "observed": "'Activity of Dmitri Volkov, last week. !640 was not read: glab failed: glab: Timeout on MergeRequest.iid. Refresh to try again. | error=true'; after Off: 'Show one person's activity slots=0'"
    },
    {
      "command": "Anna on; click Ready; click Clear filters; location.reload()",
      "observed": "after clear: 'Activity of Anna Berg, last week | dots=!640,!636'; after reload: the same"
    },
    {
      "command": "Back, Settings, click 'Light' (yamt), Back, Merge requests; repeat shots",
      "observed": "theme=light activity colour=#b49110; console hook (error/warn/onerror/rejection) after reload: '0 console errors/warnings'"
    },
    {
      "command": "just app-session shot … (page source)",
      "observed": ".omp/run/shots/mr-activity/{menu-dark,menu-light,list-dark,list-light,box-dark,box-light}.png plus box-dark-scrolled.png and box-light-scrolled.png (more kinds visible)"
    },
    {
      "command": "just app-session stop --name act",
      "observed": "{\"stopped\":\"act\",\"session\":\"ended\",… webdriver stopped, vite stopped, folder removed}"
    }
  ],
  "mutation": {
    "command": "just mutants HEAD (final): 447 killed, 2 timeout, 14 survived, 14 no-cov, 94.13%; mergeRequestActivityText.ts 98.46% (0 survived), contrast.ts 95%, themes.ts 91.99%",
    "survivors": [
      "scripts/contrast.ts:67 `ratio >= minimum.ratio`→`>` — equivalent: only a colour pair at exactly 3:1 or 4.5:1 tells them apart, and the ansi rule used the same `>=` before",
      "scripts/contrast.ts:62 panel `?? \"\"`→other string — equivalent: either way the panel is no hex, so the ratio is undefined; that line moved but did not change",
      "scripts/contrast.ts:39 `<=`→`<` knee — unchanged logic (file rewritten), was there before",
      "src/ui/mergeRequestActivityText.ts:126 exhaustive default (no-cov) — equivalent: unreachable, `never`",
      "scripts/themes.ts:69,72,90,106,110,122,139,140,199,227,243,247,277,290 — not lines I changed (survivors from before; the run mutates the whole touched file)"
    ]
  },
  "acceptance_not_run": [],
  "deviations_from_brief": [
    "The page test is in MergeRequestsPage.test.ts, not a new MergeRequestActivity.test.ts. That name differs only in case from the state slice's mergeRequestActivity.test.ts, which vue-tsc/oxlint reject (TS1149). Both files are owned. In it, `reviewButton` became `labelledButton` because the review and activity tests share it.",
    "Step 5 'a comment's click opens its page' is split: node SSR renders no click handlers, and the SFCs are SSR-compiled, so a client renderer cannot mount them. The test proves paged comments and resolves are buttons; the click itself was observed in WebKit (fixture_page log with #note_8001).",
    "contrast.ts: `ansiContrastFindings` became `contrastFindings`, driven by a MINIMUMS table (ansi 4.5, activity 3). It exports `MEASURED_TOKENS` (panel + measured tokens must be #rrggbb) and `ContrastRule`; themes.ts uses these, which also keeps it within 300 lines.",
    "Added `activityName(person, picture)` to the words file for the box header: a person's own name, otherwise Me's picture-holder name, otherwise \"Me\".",
    "activityFailedText reads 'Activity of X, last week. !640 was not read: <why>. Refresh to try again.' A full stop follows the title, and a why that already ends in one gets no second.",
    "reviewers/assignees words: GitLab's sentence with its first letter capitalised.",
    "The days field starts at 10 (or the chosen days count) each time the menu opens. Enter on the focused item applies it too. A click in the field does not apply (@click.stop).",
    "The Dot's box has role=dialog with the dot's aria-label; the area span is also data-row-control and @click.stop, as MergeRequestLinks does.",
    "Two extra screenshots, box-*-scrolled.png, show the lower kinds: the 60vh box shows only commits and a comment at the top.",
    "Needed outside Owned (docs keeper): tree.md rows for MergeRequestActivityMenu.vue, MergeRequestActivityDot.vue, MergeRequestActivityEntry.vue and mergeRequestActivityText.ts (PM6 map-check). tree.md and risk-register RK58 should name `contrastFindings`/`activity-contrast`, and RK86 should be added with its test name."
  ],
  "open_risks": [
    {
      "location": "frontend/src/ipc/index.ts:75, frontend/src/ui/mergeRequestActivity.ts:35",
      "risk": "`pnpm unused` (knip) still reports ActivityWhat and ActivityStatus, both exported by the state slice. The window needs neither name (it uses TimelineEntry['what'] and ActivityShown['status']), so the state owner should drop the exports."
    },
    {
      "location": "frontend/src/ui/MergeRequestActivityMenu.vue (menu height)",
      "risk": "At 800 px high the menu's 60vh cap cuts 'Off' below the fold; the menu scrolls to it (visible in menu-*.png)."
    },
    {
      "location": "frontend/src/ui/MergeRequestActivityMenu.vue person lines",
      "risk": "Accessible names include the picture initials ('ABAnna Berg'), as in MergeRequestPersonPicker; aria-hidden on MergeRequestPicture does not reach its initials."
    },
    {
      "location": "frontend/src/themes/*.css --color-activity",
      "risk": "Light values are lowered by HSL lightness to just over 3:1, e.g. #b49110 at 3.0007:1. VS Code's own lowering method gives different hexes; the light dot reads olive-gold."
    }
  ]
}
