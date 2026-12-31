# Slice mr-activity-state — the activity read in the window: ipc, fixture, core and state

Feature "merge-request activity", build 2 of 3, after `mr-activity-rust` and the orchestrator's `just bindings`.
`bindings.ts` then has `readActivity(username, iids)` and the types `RowActivity`, `ActivityAnswer`,
`ActivityEntry`, `Activity` and `CommentRole`. Request: `docs/slices/request-mr-activity.md` (read it whole); rules
2 (the choice and its storage), 5 and 6 (the state) are this slice's. Design: `docs/slices/briefs/mr-activity-design.md`
§2.2, §4, §7 (read those). Vision: one owner per fact: the cache and the stored choice each have one writer,
`ui/mergeRequestActivity.ts`, and "opened" comes from the row, never from a second source.

Facts (given):

- **The model ipc.** `ipc/discussionDomain.ts` `toRowDiscussions(raw, index, …)` brands the iid (`branded(…,
  isMergeRequestIid, field)`), turns times into ms with `mergeRequestDomain.ts` `toTime(raw, field)`, and pages with
  `toWebPage(raw, field)`. A bad field throws naming it. `ipc/MergeRequestSource.ts:51-53` declares `readDiscussions`.
  `ipc/tauriMergeRequests.ts:171-174` implements it through `converted(toResult(await commands…), …)`.
- **The fixture.** `ipc/fixtureMergeRequests.ts:262-300` `createFixtureMergeRequests` spreads one `…Script(log)` per
  feature (`linksScript` in `fixtureMergeRequestLinks.ts` is a small model). The fixture people are in
  `fixtureMergeRequestData.ts:76-82` (`sam` = `FIXTURE_ME` "Sam Weller", `anna` "Anna Berg", `ben` "Ben Okafor",
  `chiara` "Chiara Rossi", `dmitri` "Dmitri Volkov"). Rows run from `NEWEST_IID` 640 down; `row(index)` sets
  `author: cycled(PEOPLE, index + 1)` and `createdAt` from 2026-10-30.
- **The model queue.** One call at a time, with a generation: `ui/mergeRequestLinks.ts`. Batches with a prefix
  answer: `ui/mergeRequestDiscussionQueue.ts` (`queuedLast`, `settle`, `send`). Errors go through `attempt()` and
  `Outcome` (`ui/problem.ts`).
- **The store.** `ui/mergeRequests.ts`: `createState` (`rowsReplaced` at ~205-211 calls each queue's reset),
  `createMergeRequests` (spreads each part), the `MergeRequests` type (an intersection). `shownRows` comes from
  `ui/mergeRequestsShown.ts` `shownOf`. The person view shows how to build state over `shownRows`:
  `personViewOf(state, shown)` at ~249-260.
- **The menu's people today.** `ui/mergeRequestPersonView.ts:147-160` `shownOf`: `personLines(deps.shownRows.value,
  writers, deps.me.value, open.person)`, where `writers` comes from each read discussion's `earlier` and `last`
  authors.
- **Core words and helpers.** `mergeRequests/internal/stored.ts` `storedPerson` / `personFrom` (private today) write
  and read `"me"` and `"user:<username>"`. `ReviewFor` (Me or a person) is in `filters.ts:13`. `Viewer` is in
  `discussions.ts:43-45`.
- **The storage helper.** `ui/windowStorage.ts` `storedRecord(key, warnEvent, storage?)` is the per-repository
  record (`entryAt`, `set`, `remove`), used by `ui/mergeRequestFilters.ts:44`.
- **Problem words.** `ui/problem.ts` `MergeRequestStep` union (`:43-66`); words in `ui/problemText.ts:97`
  (`discussions: "Could not read the discussions"`).
- **Fences.** PM3: `mergeRequests/**` imports no other `src/` module and no `vue`. PM10: `ui/mergeRequest*` never
  imports a window root.

## Target

**Owned:**

- ipc: `frontend/src/ipc/MergeRequestSource.ts`, `frontend/src/ipc/activityDomain.ts` (new),
  `frontend/src/ipc/activityDomain.test.ts` (new), `frontend/src/ipc/tauriMergeRequests.ts`,
  `frontend/src/ipc/tauriMergeRequests.test.ts`, `frontend/src/ipc/fixtureMergeRequestActivity.ts` (new),
  `frontend/src/ipc/fixtureMergeRequestActivity.test.ts` (new), `frontend/src/ipc/fixtureMergeRequests.ts`,
  `frontend/src/ipc/index.ts`, `frontend/src/ipc/AGENTS.md`.
- core: `frontend/src/mergeRequests/internal/activity.ts` (new), `frontend/src/mergeRequests/internal/activity.test.ts`
  (new), `frontend/src/mergeRequests/internal/stored.ts` (export `storedPerson` and `personFrom` only),
  `frontend/src/mergeRequests/index.ts`.
- state: `frontend/src/ui/mergeRequestActivity.ts` (new), `frontend/src/ui/mergeRequestActivity.test.ts` (new),
  `frontend/src/ui/mergeRequests.ts`, `frontend/src/ui/mergeRequests.test.ts`, `frontend/src/ui/mergeRequestPersonView.ts`
  (export the writers' derivation only), `frontend/src/ui/problem.ts`, `frontend/src/ui/problemText.ts`,
  `frontend/src/ui/problemText.test.ts` (if it exists).

**Read-only:** everything else. `bindings.ts` is generated (PM4). `mergeRequestsShown.ts`, `mergeRequestFilters.ts`
and every `.vue` belong to the window slice or stay as they are.

**Non-goals:** any component, word for the window, colour or screenshot (slice `mr-activity-window`); hiding rows
(request non-goals); a retry button.

## Contract (fixed; you may add, never change)

```ts
// ipc/activityDomain.ts — re-exported from ipc/index.ts
export type Activity = /* Generated.Activity with each `page` as WebPage | null through toWebPage */;
export type ActivityEntry = { readonly at: number /* ms, toTime */; readonly what: Activity };
export type ActivityAnswer =
  | { readonly kind: "read"; readonly entries: readonly ActivityEntry[] }
  | Readonly<Exclude<Generated.ActivityAnswer, { kind: "read" }>>;
export type RowActivity = { readonly iid: MergeRequestIid; readonly answer: ActivityAnswer };
export function toRowActivity(raw: Generated.RowActivity, index: number): RowActivity;  // throws naming the field

// ipc/MergeRequestSource.ts
/** A non-empty prefix of at most Rust's ACTIVITY_BATCH distinct iids, in order, for a non-empty ask; the caller asks
 *  again for the rest. Pages in the reply were offered before it. */
readActivity(username: string, iids: readonly MergeRequestIid[]): Promise<SourceResult<readonly RowActivity[]>>;

// mergeRequests/internal/activity.ts — re-exported from mergeRequests/index.ts
export type ActivityRange =
  | { readonly kind: "weeks"; readonly count: 1 | 2 | 3 | 4 }
  | { readonly kind: "months"; readonly count: 1 | 2 | 3 }
  | { readonly kind: "days"; readonly count: number };
export type ActivityChoice = { readonly person: ReviewFor; readonly name: string | null; readonly range: ActivityRange };
export type StoredActivity = { readonly person: string; readonly name?: string; readonly range: string };
export const ACTIVITY_RANGES: readonly ActivityRange[];     // weeks 1–4, then months 1–3
export const FIRST_RANGE: ActivityRange;                    // { kind: "weeks", count: 1 }
export const MAX_DAYS = 365;
export function daysRange(typed: number): ActivityRange | null;   // whole numbers 1–MAX_DAYS, else null
export function rangeMs(range: ActivityRange): number;            // n×7×24 h | n×30×24 h | n×24 h
export function sameRange(a: ActivityRange, b: ActivityRange): boolean;
export function timeline<E extends { readonly at: number }>(
  entries: readonly E[], now: number, range: ActivityRange): readonly E[];   // at ≥ now − rangeMs; newest first; stable
export function activityFrom(stored: unknown): ActivityChoice | null;        // anything unreadable → null
export function storedActivity(choice: ActivityChoice): StoredActivity;      // range words "1w".."4w" "1m".."3m" "<n>d"

// ui/mergeRequestActivity.ts
export type TimelineEntry = ActivityEntry | { readonly at: number; readonly what: { readonly kind: "opened" } };
export type ActivityFailure =
  | { readonly kind: "refused"; readonly answer: Exclude<ActivityAnswer, { readonly kind: "read" }> }
  | { readonly kind: "failed"; readonly cause: ProblemCause };
export type ActivityStatus =
  | { readonly kind: "loading"; readonly answered: number; readonly asked: number }  // over the shown rows
  | { readonly kind: "failed"; readonly row: MergeRequestRow; readonly failure: ActivityFailure } // first in shown order
  | { readonly kind: "done" };
export type ActivityShown = {
  readonly person: Viewer;                       // "me" carries the list's `me`
  readonly range: ActivityRange;
  readonly line: PersonLine<Person> | null;      // the chosen person's menu line (picture), null if not among them
  readonly status: ActivityStatus;
};
export type Activity = {                         // spread into MergeRequests
  /** null while Off. */
  readonly activity: ComputedRef<ActivityShown | null>;
  /** personLines(shownRows, writers of the read discussions, me, chosen or Me) — the Discussions view's people. */
  readonly activityPeople: ComputedRef<readonly PersonLine<Person>[]>;
  /** Each read shown row's entries for the person, "opened" included when the row's author is the person; rows not
   *  read (loading, failed, not asked) have no key. The window filters with `timeline(entries, now, range)`. */
  readonly activityEntries: ComputedRef<ReadonlyMap<MergeRequestIid, readonly TimelineEntry[]>>;
  /** Off → on with FIRST_RANGE; on → the person changes, the range stays. */
  pickActivityPerson(person: Viewer): void;
  /** Nothing while Off. */
  pickActivityRange(range: ActivityRange): void;
  turnActivityOff(): void;
};
export function createActivity(deps: {
  readonly source: Pick<MergeRequestSource, "readActivity">;
  readonly repository: Readonly<Ref<string | null>>;
  readonly me: Readonly<Ref<string | null>>;
  readonly shownRows: Readonly<Ref<readonly MergeRequestRow[]>>;
  readonly writers: () => readonly (Person | null)[];
  readonly storage?: StorageLike;
}): Activity & { readonly rowsReplaced: () => void };
```

- The `Activity` name may clash with the ipc's `Activity` type. Rename the ipc one to `ActivityWhat` if `index.ts`
  needs it, and record that in `deviations_from_brief`.
- `MergeRequestStep` gains `"activity"`; `problemText` gets `activity: "Could not read the activity"`.

## Change

1. **The ipc.** `activityDomain.ts` `toRowActivity`; `readActivity` in `MergeRequestSource`, `tauriMergeRequests.ts`
   (with its tests: it calls the command with the username and iids, converts each row, throws naming a bad time,
   page or iid, and handles `WorkerStopped`); `index.ts` exports.
2. **The fixture.** `fixtureMergeRequestActivity.ts` `activityScript(log)`, spread into `createFixtureMergeRequests`
   for the `list` and `local` scripts (no other script answers it). It answers the first 10 distinct asked iids
   after `ACTIVITY_PAUSE_MS` 400 and logs `mergeRequests.fixture_activity { username, asked }`. Entries are built at
   answer time relative to `Date.now()`:
   - **sam on 640:** every `Activity` variant within the last 6 days:
     - commits 3 with 3 titles;
     - commits 12 with 10 titles;
     - a started comment on `src/board/card.ts` line 12 (two lines, a page);
     - a reply on Overview;
     - a resolve on `src/board/lane.ts` line 4;
     - approved, unapproved, requested changes, ready, draft, title, description;
     - reviewers `requested review from @anna`, assignees `assigned to @ben`;
     - labels added `ui`, removed `bug`.
   - **sam, the range edges:**
     - 639: a comment at now − 7 d + 1 min; 638: an edited title at now − 7 d − 1 min;
     - 637: approved at now − 3 d + 1 min; 635: approved at now − 3 d − 1 min;
     - 630: commits at now − 89 d; 629: a comment at now − 91 d.
   - **anna:** 640 labels 30 min ago; 636 a comment 2 d ago; 633 reviewers 10 d ago.
   - **ben:** 634 commits 1 d ago (on another author's row); 620 a comment 400 d ago.
   - **chiara:** nothing.
   - **dmitri:** row 640 answers `failed { message: "glab: Timeout on MergeRequest.iid" }`, the others read with no
     entries.
   - Every comment page is `${ORIGIN}/-/merge_requests/<iid>#note_<n>`.
   - Tests pin the edges and dmitri's failure.
3. **The core.** `mergeRequests/internal/activity.ts` per the Contract. Export `storedPerson` / `personFrom` from
   `stored.ts` and use them (never a copy). Tests:
   - both ends of every range kind, at the start of the range exactly and 1 ms older;
   - `daysRange(0)`, `(1)`, `(365)`, `(366)`, `(2.5)` and `(NaN)`;
   - a month = 30 × 24 h across a daylight-saving change;
   - newest first and stable for equal times;
   - the stored round trip of each range and person;
   - unknown or broken stored values read as null.
4. **The writers.** In `mergeRequestPersonView.ts`, move its writers' derivation into one exported function (for
   example `discussionWriters(rows, loads)`). The person view calls it, and `createActivity` gets it through `writers`.
5. **The state.** `ui/mergeRequestActivity.ts` per design §4:
   - **Storage:** `storedRecord("yamt.mergeRequests.activity", "mergeRequests.activity_storage_failed", storage)`,
     keyed by `repository`; the entry is removed on Off.
   - **The cache:** a `shallowRef` replaced whole, with a generation.
   - **Asking:** one call at a time; up to 10 iids per ask (Rust cuts to its batch); shown rows without an entry, in
     shown order; asked only when the username is known.
   - **Settling:** an answered row → `read` or `refused`; a sent row the prefix left out → no entry; an `Outcome`
     failure → each sent row `failed`; a settle under an older generation changes nothing.
   - **Resets:** `rowsReplaced` bumps the generation and empties the cache; a person change and Off do the same;
     a range change does not.
   - **Derived:** `activityEntries` adds `{ kind: "opened", at: row.createdAt }` to a read row when
     `row.author?.username` is the person's username. `status` and `line` are derived, never stored.
   - **Logging:** `mergeRequests.activity_read { asked, answered, failed, ms }`.
6. **The store.** `ui/mergeRequests.ts`: build it in `createMergeRequests` after `shownOf` (it needs `shownRows`).
   Wire `rowsReplaced` from `createState`'s `rowsReplaced` through a hook as `viewReplaced` does, or construct it so
   the one `rowsReplaced` calls it. Add `Activity` to `MergeRequests` and spread it. Update `mergeRequests.test.ts`'s
   fake source (`readActivity`).

## Acceptance

- Tests (names may differ; each proves what it says):
  - core: `an_entry_at_the_start_of_the_range_is_inside_and_one_ms_older_is_not` (each kind),
    `a_month_is_thirty_days_of_24_hours`, `days_range_takes_whole_days_from_1_to_365`,
    `the_timeline_is_newest_first`, `a_stored_choice_round_trips`, `a_broken_stored_choice_reads_as_off`;
  - ipc: `toRowActivity_brands_the_iid_and_turns_times_into_ms`, the `readActivity` tauri test, the fixture's edges
    and dmitri's failure;
  - state:
    - `only_shown_rows_are_asked_in_shown_order`;
    - `rows_the_answer_left_out_are_asked_again`;
    - `a_filter_change_asks_only_rows_never_read` (RK85);
    - `a_range_change_asks_nothing` (RK85);
    - `a_late_answer_for_the_previous_person_is_dropped` (RK85);
    - `refresh_reads_the_shown_rows_again`;
    - `off_forgets_the_choice_and_the_entries`;
    - `the_choice_is_remembered_per_repository`;
    - `clear_filters_keeps_the_activity` (RK85);
    - `opened_comes_from_the_row`;
    - `a_failed_row_is_named_in_the_status_and_read_rows_keep_their_entries`;
    - `nothing_is_asked_before_me_is_known`;
  - the person view's tests still pass unchanged.
- `pnpm -C frontend typecheck`, `lint`, `fmt:check`, `test` clean; `just mutants HEAD` for the changed `.ts`.
- `pnpm -C frontend exec tsx scripts/fences.ts` (or the `fences.test.ts` run) shows no new fence finding (PM3,
  PM10).

## Skills

`skill://ts-conventions`, `skill://vue-conventions`, `skill://ipc-contract`, `skill://risk-register` (RK53, RK60,
RK75; the proposed RK85 in design §7), `skill://verification`.
