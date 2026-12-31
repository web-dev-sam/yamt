# MrActivityState

Agent output (`agent://MrActivityState`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-31T21-12-25-171Z_01a2cdf2-6753-73bc-b30e-c504e70edacf/MrActivityState.md), collected 2026-12-31T23:30:38.444Z.

{
  "summary": "The window can now read one person's activity. ipc: `readActivity` + `toRowActivity` (activityDomain.ts), a fixture `activityScript` with sam/anna/ben/dmitri entries and range edges. Core: `mergeRequests/internal/activity.ts` (ranges, timeline, stored choice). State: `ui/mergeRequestActivity.ts` (choice per repository, people, entries with opened, status), queue in `ui/mergeRequestActivityQueue.ts` (one call, generation, prefix re-ask, log), wired into `createMergeRequests` and the list refresh. New problem step: `activity`.",
  "files_changed": [
    "frontend/src/ipc/activityDomain.ts",
    "frontend/src/ipc/activityDomain.test.ts",
    "frontend/src/ipc/MergeRequestSource.ts",
    "frontend/src/ipc/tauriMergeRequests.ts",
    "frontend/src/ipc/tauriMergeRequests.test.ts",
    "frontend/src/ipc/fixtureMergeRequestActivity.ts",
    "frontend/src/ipc/fixtureMergeRequestActivity.test.ts",
    "frontend/src/ipc/fixtureMergeRequests.ts",
    "frontend/src/ipc/index.ts",
    "frontend/src/ipc/AGENTS.md",
    "frontend/src/mergeRequests/internal/activity.ts",
    "frontend/src/mergeRequests/internal/activity.test.ts",
    "frontend/src/mergeRequests/internal/stored.ts",
    "frontend/src/mergeRequests/index.ts",
    "frontend/src/ui/mergeRequestActivity.ts",
    "frontend/src/ui/mergeRequestActivity.test.ts",
    "frontend/src/ui/mergeRequestActivityQueue.ts",
    "frontend/src/ui/mergeRequestDiscussionRows.ts",
    "frontend/src/ui/mergeRequestPersonView.ts",
    "frontend/src/ui/mergeRequests.ts",
    "frontend/src/ui/mergeRequests.test.ts",
    "frontend/src/ui/problem.ts",
    "frontend/src/ui/problemText.ts",
    "frontend/src/ui/problemText.test.ts"
  ],
  "tests_added": [
    {
      "name": "core an_entry_at_the_start_of_the_range_is_inside_and_one_ms_older_is_not",
      "proves": "RK85 for weeks, months and days: inside when now − rangeMs ≤ at; 1 ms older is out; future entries are in"
    },
    {
      "name": "core a_month_is_thirty_days_of_24_hours, days_range_takes_whole_days_from_1_to_365, the_timeline_is_newest_first",
      "proves": "30×24 h across a DST change; daysRange 0/1/365/366/2.5/NaN/-3; newest first and stable for equal times"
    },
    {
      "name": "core a_stored_choice_round_trips, every_listed_range_round_trips, a_broken_stored_choice_reads_as_off",
      "proves": "person and range words round trip; unknown, out-of-range, malformed or non-string values read as Off"
    },
    {
      "name": "ipc toRowActivity_brands_the_iid_and_turns_times_into_ms (+ non-read answers, bad entry)",
      "proves": "every Activity variant passes through, at → ms, a bad field throws naming rows[i].answer.entries[j]"
    },
    {
      "name": "tauri readActivity_calls_the_command_…, readActivity throws on …, WorkerStopped row",
      "proves": "command args, conversion, bad time/comment page/resolve page/iid throw naming the field, IPC failure passes back"
    },
    {
      "name": "fixture edges, sam 640, anna and ben, dmitri, first ten, per page script",
      "proves": "edges ±1 min of 7 d / 3 d and 89/91 d, every kind on !640, the people's entries, dmitri's failure, first 10 distinct iids + log, entries only for list/local"
    },
    {
      "name": "state only_shown_rows_…, rows_the_answer_left_out_…, a_filter_change_…, a_range_change_asks_nothing",
      "proves": "RK85: batches of 10 in shown order, the left-out prefix re-asked, filter change asks only unread rows, range change asks nothing"
    },
    {
      "name": "state a_late_answer_for_the_previous_person_is_dropped, person change hides at once, pre-refresh answer dropped",
      "proves": "RK85: the generation drops stale answers, and derived state never shows another person's entries"
    },
    {
      "name": "state refresh_reads_…, off_forgets_…, the_choice_is_remembered_per_repository, no repository",
      "proves": "rowsReplaced empties and re-reads; Off removes the entry and the cache; one stored choice per repository"
    },
    {
      "name": "state opened_comes_from_the_row, a_failed_row_is_named_…, failed call, nothing_is_asked_before_me_is_known",
      "proves": "opened comes from row.author/createdAt (null authors too); the first failed shown row is named and read rows keep their entries; me unknown means no ask"
    },
    {
      "name": "state logging, storage failure, immediate ask, people and line",
      "proves": "log { asked, answered, failed, ms } counts only sent rows; warn event; stored choice asked at once; menu people include writers; line is the chosen one"
    },
    {
      "name": "store clear_filters_keeps_the_activity, a_list_refresh_reads_the_activity_of_the_shown_rows_again",
      "proves": "RK85 in the store: Clear filters leaves the choice and the storage key and asks only unread rows; a list Refresh re-reads the shown rows"
    }
  ],
  "smoke_evidence": [
    {
      "command": "pnpm -C frontend typecheck",
      "observed": "typecheck=0 (vue-tsc -b, no output)"
    },
    {
      "command": "pnpm -C frontend lint",
      "observed": "lint=0 (oxlint --type-aware && eslint: no errors)"
    },
    {
      "command": "pnpm -C frontend fmt:check",
      "observed": "fmt=0, All matched files use the correct format."
    },
    {
      "command": "pnpm -C frontend test",
      "observed": "Test Files 325 passed (325); Tests 5015 passed (5015); this includes the unchanged mergeRequestPersonView.test.ts"
    },
    {
      "command": "pnpm -C frontend exec tsx scripts/fences.ts",
      "observed": "fences=0, no findings (PM3, PM10)"
    },
    {
      "command": "pnpm -C frontend unused (knip, not in this slice's acceptance)",
      "observed": "6 unused exported types, all for the window slice: ActivityWhat (activityDomain.ts, index.ts), ActivityFailure, TimelineEntry, ActivityStatus, ActivityShown"
    }
  ],
  "mutation": {
    "command": "just mutants HEAD (final run): 1654 killed, 93 survived, 9 no-cov, 94.19%. activityDomain 100%, ActivityQueue 98.78%, Activity 96.99%, core activity.ts 77.24%, fixture 83.52%",
    "survivors": [
      "mergeRequests/internal/activity.ts:31-45,47 (ACTIVITY_RANGES, FIRST_RANGE, UNIT_WORDS, DAYS_WORD regex) — gate-covered: module-level, the runner does not re-evaluate it (#732); ranges/round-trip/broken-word tests pin them",
      "ipc/fixtureMergeRequestActivity.ts:18-51 (constants, EDGES, ANNA/BEN, COMMIT_TITLES) — gate-covered: module-level (#732); the fixture tests pin iids, times and title counts",
      "ipc/fixtureMergeRequestActivity.ts:79,86,120 comment text and a commit title — equivalent: fixture display copy that no contract reads",
      "mergeRequests/internal/activity.ts:96 `groups?.[…]`→`groups[…]` — equivalent: groups always exist on a match",
      "mergeRequests/internal/activity.ts:97 count===undefined→false — equivalent: daysRange(NaN) is null",
      "ui/mergeRequestActivity.ts:95 `choice?.name`→`choice.name` — equivalent: choice is null only on the Me path, which returns earlier",
      "ui/mergeRequestActivity.ts:171 name cond→true — equivalent: Me's undefined name is dropped by JSON and read back as null",
      "ui/mergeRequestActivity.ts:196 at===null→false — equivalent: entryAt(null) is undefined, and activityFrom(undefined) is null",
      "ui/mergeRequestActivity.ts:229 `before?.()`→`before()` — wiring: the store always sets the person view's hook first",
      "ui/mergeRequestActivityQueue.ts:46 generation +1→−1 — equivalent: any change of generation drops stale answers"
    ]
  },
  "acceptance_not_run": [],
  "deviations_from_brief": [
    "The ipc's generated-Activity alias is named `ActivityWhat` (activityDomain.ts and index.ts) because ui/mergeRequestActivity.ts exports `Activity`.",
    "stored.ts exports `storedPerson` and `reviewFrom`, not `personFrom`. The private reviewFrom already turns an unknown word into ReviewFor | null, and activityFrom needs exactly that, so exporting it avoids a copy. personFrom stays private (knip: no export without an importer).",
    "Main approved: discussionWriters(rows, loads) is in ui/mergeRequestDiscussionRows.ts, and the person view imports it, because mergeRequestPersonView.ts would have gone past 300 lines.",
    "Main approved: new file ui/mergeRequestActivityQueue.ts holds the cache, generation, send/settle and log, which kept mergeRequestActivity.ts under 300 lines. ActivityFailure is defined there and re-exported unchanged from mergeRequestActivity.ts.",
    "Store wiring is `activityOf(state, shownRows)` in mergeRequestActivity.ts. It chains `state.viewReplaced` after the person view's hook. In mergeRequests.ts the change is `const view = { ...personViewOf(…), ...activityOf(…) }`, and `dueDatesOf` became one line.",
    "ActivityLoad has no `loading` kind (design §4 had one). A row in flight has no entry: one call at a time makes the mark unobservable, and mutation showed it was dead code.",
    "A person change does not empty the cache in pickActivityPerson. The derived state hides another person's loads at once (cache.username compared with the chosen one), and the next ask empties the cache under a new generation. Off and rowsReplaced still empty it at once.",
    "Fixture: `activityScript(log, withEntries)` takes a flag. createFixtureMergeRequests passes true for ?mr=list and ?mr=local; every other script answers each row read with no entries. I read \"no other script answers it\" as \"has no entries\", not \"never replies\".",
    "Fixture: !634 is ben's own row (row(6).author = ben), so \"ben 634 commits on another author's row\" does not hold. I kept iid 634 as the brief gives it.",
    "The fixture log field `asked` is the iids joined with commas, as fixture_discussions logs `iids`.",
    "Week and month count literals use named constants (TWO/THREE/FOUR): no-magic-numbers flags numeric literal types and `as const` arrays. The types match the Contract.",
    "ipc/AGENTS.md gained a paragraph on readActivity. The docs keeper still updates tree.md/state.md for the five new source files (PM6 map-check)."
  ],
  "open_risks": [
    {
      "location": "frontend/src/ui/mergeRequestActivity.ts:31-45",
      "risk": "knip (`pnpm unused`) fails until the window slice imports ActivityWhat, TimelineEntry, ActivityFailure, ActivityStatus and ActivityShown."
    },
    {
      "location": "frontend/src/ui/mergeRequestActivity.ts:89",
      "risk": "viewerOfChoice repeats part of core viewerOf (me-equal-username → Me) but names a person from the stored name, not from the row reviewers."
    },
    {
      "location": "frontend/src/ui/mergeRequestActivityQueue.ts:93",
      "risk": "Loads are keyed by iid only. A repository change inside one window with the same username would reuse loads until the next list refresh; I assume a window's project does not change."
    },
    {
      "location": "frontend/src/ui/mergeRequests.ts:267",
      "risk": "mergeRequests.ts is at 297 of 300 lines and createMergeRequests at 40 of 40; the next feature here needs a split."
    }
  ]
}
