# MrListFixesWeb

Agent output (`agent://MrListFixesWeb`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-07T11-28-34-760Z_01a25043-41c8-70d7-9791-3f127c29f649/MrListFixesWeb.md), collected 2026-12-07T11:47:42.719Z.

{
  "summary": "Clear filters (the slice's `clearAll`) now also empties the search. The button shows while the new `clearable` computed is true: a filter is set or the search has text. Resolve/Continue replies and refused opens are now toasts, not lines under the row. `mergeRequestToasts.ts` `createToasts` is the only writer: a new message for the same iid replaces the old toast, at most four are kept, a success closes after 8 s, and timers are cleared on dismiss, replace and drop. `MergeRequestToasts.vue` shows them fixed at the bottom right. The `replied` and `refused` row states are removed.",
  "files_changed": [
    "frontend/src/ui/mergeRequestToasts.ts",
    "frontend/src/ui/mergeRequestToasts.test.ts",
    "frontend/src/ui/MergeRequestToasts.vue",
    "frontend/src/ui/mergeRequests.ts",
    "frontend/src/ui/mergeRequests.test.ts",
    "frontend/src/ui/mergeRequestActions.ts",
    "frontend/src/ui/mergeRequestsPages.ts",
    "frontend/src/ui/MergeRequestRow.vue",
    "frontend/src/ui/MergeRequestsView.vue",
    "frontend/src/ui/MergeRequestsPage.test.ts",
    "frontend/src/ui/AGENTS.md"
  ],
  "tests_added": [
    {
      "name": "mergeRequests.test: a row is shown only when it passes the filters and matches the search; Clear filters empties both",
      "proves": "Flipped contract test: clearAll empties both the filters and the search, every row shows again, and clearable goes true then false."
    },
    {
      "name": "mergeRequests.test: a search text alone offers Clear filters, which empties it",
      "proves": "With only search text set, clearable is true and Clear filters empties the search."
    },
    {
      "name": "mergeRequests.test: opening… a refusal is a toast / resolve, continue, second click, next click (reworked)",
      "proves": "The writers show toasts with the existing words (`openReplyText`, `rowReplyText`) and the row's title, the row's state is cleared after the reply, and a later reply replaces the row's toast."
    },
    {
      "name": "mergeRequests.test: failed open / failed resolve|continue (added assertion)",
      "proves": "A failed call shows no toast."
    },
    {
      "name": "mergeRequestToasts.test (6 tests)",
      "proves": "Title from rows; same iid replaces, newest last; unique ids; a fifth drops the oldest; a success closes at 8000 ms not 7999; a refusal stays; dismiss, replace and drop clear timers."
    },
    {
      "name": "MergeRequestsPage.test: a refused Resolve is a toast naming its merge request, not a line under the row",
      "proves": "After an SSR render of the page, the refusal text appears exactly once, inside the toast list, with role=alert, !624, the title and text-problem-error."
    }
  ],
  "smoke_evidence": [
    {
      "command": "pnpm -C frontend fmt:check; typecheck; lint; test; unused (= just web-unused); sfc-order",
      "observed": "All matched files use the correct format; vue-tsc -b and oxlint+eslint finished with no errors; Test Files 318 passed (318), Tests 4859 passed; knip no findings; sfc-order clean. `just map-check`: map-check: ok"
    },
    {
      "command": "just app-session start-fixture --name mrl --diff --mr list --open-mr --size 1280x800 (WebKit MiniBrowser on a private display); dark: click Ready, type 'fixture', click Clear filters",
      "observed": "before: clearBtn=true search=\"fixture\" summary=0 of 40; after: clearBtn=false search=\"\" draft=All summary=40 of 40 merge requests"
    },
    {
      "command": "dark: type 'keep' (search only), click Clear filters",
      "observed": "before: clearBtn=true search=\"keep\" draft=All 4 of 40; after: clearBtn=false search=\"\" 40 of 40"
    },
    {
      "command": "light (data-theme=light): Drafts + 'board' → Clear filters; then 'board' only → Clear filters",
      "observed": "before: clearBtn=true search=\"board\" draft=Drafts 1 of 40 → after: clearBtn=false search=\"\" draft=All 40 of 40; search only: clearBtn=true, 12 of 40 → after: clearBtn=false, 40 of 40. Shot /tmp/mrl-a3-light.png"
    },
    {
      "command": "dark: click 'Resolve conflicts of !624' (the fixture's localAhead refusal), read toasts and the row",
      "observed": "toasts: [\"alert|!624Speed up the board query Your local feature/fixture-624 has commits that GitLab's … Push or move them first.|1268,752|rgb(246, 107, 113)\"], rowStatus=0 (no p[role] in the row). Shot /tmp/mrl-b1-refusal-dark.png shows it bottom right over the list"
    },
    {
      "command": "Dismiss (×); then Resolve !624 twice (list scrolled so the button is clear of the toast)",
      "observed": "after ×: []; after the second reply: '1 sameElement=false' (one toast, a new element: replaced)"
    },
    {
      "command": "Show Diff on !639, !638, !637 (open refusals) + Resolve !640 (success) after the !624 toast: five messages",
      "observed": "4 toasts: alert !639, alert !638, alert !637, status !640 'Merging main into feature/fixture-640 in a new window.' (!624 dropped). Shot /tmp/mrl-b2-stack-dark.png"
    },
    {
      "command": "read the toasts at the reply ≈ t0+0.5 s, then again 6 s and 8.7 s later",
      "observed": "t=…939541: 4 toasts incl. status !640; t=…945572: still 4; t=…948290: 3, !640 closed by itself (8 s timer; the exact boundary is pinned by the fake-timer unit test)"
    },
    {
      "command": "light: Show Diff !639 again, read toasts",
      "observed": "!639 moved to the bottom (replaced, newest last); alert colour rgb(229, 82, 48), panel rgb(247, 248, 249). Shot /tmp/mrl-b3-stack-light.png"
    }
  ],
  "mutation": {
    "command": "just mutants HEAD: 269 killed, 5 survived, 2 no-cov (97.46%); Toasts.ts 40/2, mergeRequests.ts 112/2, Pages.ts 41/0, Actions.ts 76/1/2nc",
    "survivors": [
      "frontend/src/ui/mergeRequestToasts.ts:34 timers.delete(id) removed — equivalent: only an entry for a timer that already fired or was cleared would stay in the private map; clearTimeout on it does nothing, so no behaviour can be observed.",
      "frontend/src/ui/mergeRequestToasts.ts:44 shownCount += 1 → -= 1 — equivalent: ids count down instead of up but stay unique; nothing orders by id.",
      "frontend/src/ui/mergeRequests.ts:146 (stale check) and :202 (viewReplaced?.()) — on unchanged lines, not mine.",
      "frontend/src/ui/mergeRequestActions.ts:52 (exhaustive default, no coverage) and :91 (useAskedRow watch) — on unchanged lines, not mine."
    ]
  },
  "acceptance_not_run": [],
  "deviations_from_brief": [
    "Row replies reach `show` through a `replied(iid, reply)` callback in createRowActions' deps. A direct `rowReplyText` call from mergeRequestActions.ts made a PM5 import cycle (fences.test). `pageState` in mergeRequestsPages.ts maps each reply to a toast.",
    "`pageState` (in mergeRequestsPages.ts) also builds `openings` and `pageProblem` and holds `rowActions`. This keeps `mergeRequests.ts` under its 300-line cap and `createState` under 40 lines. `State` now takes `PageState` instead of separate fields.",
    "'Replaces the toast of the same iid' is done as drop-and-append, so the new message sits last (request rule 2: newest at the bottom) rather than taking the old one's place.",
    "Toast title: read from the slice's `rows` (all loaded rows, not only the shown ones) by iid when `show` runs; empty if the row is no longer listed.",
    "`clearable` is a new computed on the slice (`MergeRequests`) so the contract test can read it; the View reads it in place of its `filtered`/`isFiltered`.",
    "New component `MergeRequestToasts.vue` (VU15 reason): it presents the window-wide toast stack, which no existing component owns.",
    "`RowActing` and `Opening` stay as one-variant `{ kind }` types so `claimRow`/`setRow` keep working unchanged.",
    "`skill://project-map/tree.md` / `state.md` (not owned) need rows for `mergeRequestToasts.ts` (owner and only writer of `toasts`) and `MergeRequestToasts.vue`; `just map-check` passes without them today.",
    "Screenshots are in /tmp (mrl-a1-filter-search.png, mrl-a2-search-only.png, mrl-a3-light.png, mrl-b1-refusal-dark.png, mrl-b2-stack-dark.png, mrl-b3-stack-light.png); WebDriver wrote the first two into the repo root and I moved them."
  ],
  "open_risks": [
    {
      "location": "frontend/src/ui/MergeRequestsView.vue:245",
      "risk": "Clicking 'Clear filters' removes the button (v-if), so focus falls to <body>. This happened before too and does not move focus into the search (rule A1), but a keyboard user loses their place."
    },
    {
      "location": "frontend/src/ui/MergeRequestToasts.vue:13",
      "risk": "The stack covers the bottom-right row controls (e.g. a row's Resolve/Show Diff) until it is dismissed or closes by itself. The request accepts this ('over the list'); WebDriver could still click through to the button underneath."
    },
    {
      "location": "frontend/src/ui/mergeRequestToasts.ts:52",
      "risk": "Success timers use the global setTimeout and are not cleared when the page unmounts. A pending 8 s dismiss only filters the slice's own list, which is harmless."
    }
  ]
}
