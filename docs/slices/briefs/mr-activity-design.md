# Design — one person's recent activity as a dot on each merge-request row

Request `docs/slices/request-mr-activity.md` (rules 1–6, acceptance, non-goals); brief
`docs/slices/briefs/mr-activity-design-brief.md`; scout facts `.omp/run/notes/PlanScoutPersonActivity.md` (cited as
"scout §n"). Base: main `cc3472d2`. Proposed plan §2 #212 (text in §7).

## 0. What was measured, and how

This design session had no shell, so the owner's logged-in glab could not run. Instead, every GitLab fact below
marked **measured** comes from read-only GETs to gitlab.com's public API, logged out, on 2026-12-31: GraphQL queries
sent as `GET https://gitlab.com/api/graphql?query=…&variables=…`, and REST `GET /api/v4/users/:username/events`. They
ran against the public project `gitlab-org/gitlab` (3,429 open merge requests, measured). Logged out, GitLab's
complexity limit is 200 (measured, `queryComplexity.limit`); logged in it is 250 (`crates/merge-requests/src/query.rs`
list-query comment). The time of a 10-merge-request batch through glab was **not measured**. Slice
`mr-activity-rust` step 1 measures it logged in through glab, and that number decides `ACTIVITY_BATCH` (§3.1).

## 1. The source (question 1)

### 1.1 What each source gives, measured

**(b) Each listed merge request's notes, system notes included**: `MergeRequest.notes` (GraphQL), plus
`MergeRequest.resourceLabelEvents` for labels.

- Every note comes with `system`, `systemNoteMetadata { action }`, `author { username }`, `body`, `createdAt`, `url`,
  `position` and `discussion { id resolvedAt resolvedBy { username } }`. Measured on !287739, !284933, !286724 and 7
  others. The notes come oldest first (the cursor encodes `created_at`, `id`, measured).
- `systemNoteMetadata.action` names each system note's kind. Measured values:
  - `commit`: "added 1 commit\n\n<ul><li>d8c9751ce12f91e6f594feae2cac720976f12049 - Apply 1 suggestion(s) to 1 file(s)</li></ul>\n\n[Compare with previous version](…)"
  - `approved`: "approved this merge request"
  - `requested_changes`: "requested changes"
  - `title`: "marked this merge request as \*\*ready\*\*", and also a title change, `<p>changed title from <code class="idiff">…</code> to …</p>`
  - `description`: "changed the description"
  - `reviewer`: "requested review from @bemcgrew"
  - `assignee`: "assigned to @rfarber"
  - `discussion`: "resolved all threads"
  - also `outdated`, `cross_reference`, `duo_agent_started` and `duo_agent_completed`
- GitLab's own source gives the texts it did not show in the sample
  (`app/services/system_notes/merge_requests_service.rb`, master, read 2026-12-31):
  - `unapprove_mr`: "unapproved this merge request", action `unapproved`
  - `handle_merge_request_draft`: "marked this merge request as \*\*draft\*\*" or `READY_NOTE`, action `title`
  - `resolve_all_discussions`: "resolved all threads", action `discussion`
  - The file itself says: "Other code finds these notes by their text."
- A commit note's body is defined in `app/services/system_notes/commit_service.rb`:
  - The first line is `added N commit(s)`, where N is all commits, existing ones included.
  - Then a `<ul>` with one `<li>` per new commit, `<li><id> - <title></li>`, with the title HTML-escaped by
    `content_tag`.
  - `NEW_COMMIT_DISPLAY_LIMIT = 10`: past ten, the oldest commits fold into one `<li><a>...<b> - N earlier commits</li>`.
  - Existing commits show as one `<li><a>...<b> - N commits from branch <code>main</code></li>`.
  - The id is the full SHA today ("Full SHAs: abbreviated prefixes collide…", #614048). Older GitLab wrote `short_id`
    [INFERENCE from that comment].
- **The doer of a commit note is the pusher.** On !287739 (by `rfarber`), `kevenhughes` is the author of
  "added 1 commit" at 2026-12-31T19:12:28Z (measured). His push event for the same time names branch
  `docs-compute-minutes-wrong-namespace` in project 278964 (measured, §1.1 (a)).
- **Thread replies are included.** Notes with gid `gid://gitlab/DiscussionNote/…` are in the flat connection
  (measured, !286724). That is the type the events API does not support (scout §4).
- **Resolved threads.** `discussion.resolvedAt` and `resolvedBy` are on every note of the discussion. Measured:
  `fac8af…` resolved by `bemcgrew` at 18:41:20, at the same second as her "resolved all threads" note.
  - Unresolving writes nothing. `Discussions::UnresolveService#execute` calls `@discussion.unresolve!` and creates
    no note. `ResolveService` writes no per-thread note either (both read on master, 2026-12-31).
  - So **"reopened a thread" is given by no source**, and a resolve undone later is lost (§1.3).
- **Labels** come only from `resourceLabelEvents { action (ADD|REMOVE) createdAt user { username } label { title } }`
  (measured, !287739: nine `ADD` events by three users). No label note appeared in the flat notes of the 10 merge
  requests (measured).
  - The field has no `experiment` mark in `app/graphql/types/merge_request_type.rb` (master). The GitLab version that
    added it is **[unverified]**.
  - `discussionsWithActivity` (synthetic notes for label, milestone and state changes) is `experiment: 19.2`, so it is
    not used.
- **Fork merge requests are included.** !286724 comes from a fork: its failed job runs under
  `gitlab-community/gitlab-org/gitlab`. Its "added 1 commit" notes are on the target project's merge request, written
  by the fork's author `AnythingLinux` (measured).
- **Edits of title and description** come as `title` and `description` notes (measured).
- **Opened** is not a note. It is the row's own `author` and `createdAt`, already in the list query
  (`query.rs:79-101`).

**(a) The person's events**, `GET /users/:id/events`. Measured for `kevenhughes`, `after=2026-12-29`:

- Actions seen: `pushed to` (with `push_data.ref` the branch only, `commit_count`, one `commit_title`), `accepted`
  (merged), `commented on` (target `Note`), `approved`, `deleted` (a branch).
- **Missing**: his resolve of all threads on !287739 at 19:12:27 (a `discussion` note, measured in (b)) has no
  event. The same goes for ready/draft, title/description edits, reviewers, assignees and labels: none is an event
  action (scout §4, the contributions-calendar list).
- A push names a branch, not a merge request. Mapping it needs `source_branch=` per branch, which is ambiguous for a
  reused branch [INFERENCE] (scout §4).
- A push to a fork carries the fork's `project_id` [INFERENCE from the measured `project_id` on each push]. It is
  missed unless every fork is known.
- The `after`/`before` filters exclude the named day, and visibility filtering after pagination can return empty
  pages (scout §4).

**(c) A mix.** (b) already covers everything (a) gives for this project (opened, pushed, commented, approved). Adding
(a) adds calls and a branch-to-merge-request mapping, and no kind.

### 1.2 Which of rule 4's kinds each gives

| rule 4 kind | (a) events | (b) notes + label events |
| --- | --- | --- |
| opened the merge request | `created` | the row's `author`/`createdAt` (no read) |
| added commits (count, titles) | `pushed to`: a branch, one title, the fork's project | `commit` note by the pusher: count and up to 10 titles |
| comment or reply, others' threads too | `commented on`; replies (`DiscussionNote`) missing | every person note, replies included, place and page |
| resolved a thread | none | `discussion.resolvedBy`/`resolvedAt` (the current state) |
| reopened a thread | none | **none**: GitLab records no unresolve |
| approved / revoked | `approved` / none | `approved` / `unapproved` notes (+ `requested_changes`, §2.2) |
| marked ready / draft | none | `title` note, by its text |
| edited title / description | none | `title` / `description` notes |
| changed reviewers / assignees | none | `reviewer` / `assignee` notes |
| changed labels | none | `resourceLabelEvents` |

### 1.3 Cost: 3 months on a busy project

The range does not change the cost of (b). GraphQL `notes` has no date argument (the introspected `MergeRequest.notes`
takes `filter`, `after`, `before`, `first`, `last`), so a row costs the same for 1 week as for 3 months. The cost
grows with the rows shown and their note counts.

- **Note counts.** Of the 100 most recently updated open merge requests of gitlab-org/gitlab, 6 have more than 100
  notes, at most 169 (measured, `notes { count }`).
- **One batch of the 10 busiest of those** (!278431, !286320, !277182, !285888, !257253, !280336, !284933, !286724,
  !281602, !273279) with the full query of §3.1 (notes `first: 100` with `discussion`, label events `first: 100`):
  - `queryComplexity` 137 of 200, logged out (measured; the score depends on the query's shape, not the data).
  - 6 of the 10 answered `notes.pageInfo.hasNextPage: true`; none had more than 100 label events (measured).
  - So that batch takes 1 call plus 6 single-merge-request calls for second pages.
- **Time is unmeasured.** The closest measured number: the discussions query (every note of every discussion)
  without `bodyHtml` took 19.7 s for the 10 busiest of 100 (architecture §3.9, `discussions.rs:34-37`). That is
  close to glab's 20 s (`crates/gitio/src/glab.rs:14`).
  - The activity query reads at most 100 notes and 100 label events per merge request per call, so it is bounded
    where the discussions query is not [INFERENCE: faster]. Slice `mr-activity-rust` step 1 measures it.
- **The whole list.** For the list's 500-row cap (`lib.rs:87-89`), (b) costs ⌈500 / 10⌉ = 50 batch calls, plus
  about 6 % of rows needing a second page (≈ 30 calls). That is about 80 glab runs, one at a time, top row first, so
  dots fill from the top. At 5–10 s each that is 7–13 min for all 500 rows of gitlab-org [INFERENCE]. A filtered list
  of 30 rows takes 3 calls.
- **(a) for comparison.** `kevenhughes` had fewer than 50 events in under 2 days (measured, one page of 50). For 90
  days that is ~2–3k events, ~27 pages of 100, across all his projects [INFERENCE]. Fewer calls, but it misses the
  kinds above.

**Decision: (b).** It is the only source that gives rule 4's kinds with the person as the doer and a time. Push to
someone else's merge request, thread replies and forks are measured above. Rule 4's "reopened a thread" cannot be
given by any source. The design drops it, as the request allows ("the design measures which GitLab can give"). This
also meets rule 5: the read is per shown row.

## 2. Reuse or separate read (question 2)

### 2.1 Why the discussions read cannot carry it

- `open_notes` keeps only `resolvable && !resolved` discussions (`discussions/turn.rs:16-29`).
- `person_notes` drops every system note (`:39-42`).
- `OpenDiscussion.earlier` has no times (`discussions.rs:107-114`).
- Its query reads `bodyHtml` for every note of every discussion: 19.7–23.5 s for the 10 busiest
  (`discussions.rs:34-37`). It has no room for label events.
- Its queue follows the "Discussion details" setting (full / lazy / off, plan #163; RK61 allows details while "Off"
  only for the person view). Activity must read whatever that setting says (rule 6 says nothing of the setting).
- Carrying the timeline there would change `RowDiscussions` for every consumer: the box, review order (#165, #209),
  the person view (#193). It would also make the box's data and the timeline's data one piece with two meanings.

### 2.2 Separate read, one owner per fact (vision 2)

| fact | one source | one owner (writer) |
| --- | --- | --- |
| who opened a row, when | the list's `MergeRequestRow.author`/`createdAt` | `ui/mergeRequestsList.ts` (unchanged) |
| one person's notes, label events and resolves on a row | `read_activity` (new) | `ui/mergeRequestActivity.ts` cache (new) |
| the chosen person and range | `localStorage` `yamt.mergeRequests.activity` (new key) | `ui/mergeRequestActivity.ts` (new) |
| open discussions, turns | `read_discussions` (unchanged) | `ui/mergeRequestDiscussions.ts` (unchanged) |

- The menu's people are the Discussions view's: `personLines(shownRows, writers of the read discussions, me,
  chosen)` (`mergeRequestPersonView.ts:147-160`). They are read from the discussions queue, never written by
  activity. The writers' derivation moves to one exported function both menus call.
- "Requested changes" (`requested_changes`) is kept beside approved and revoked. It is the same family of review
  verdict and was measured on two merge requests. This refines rule 4's "approved or revoked" and reopens no rule.
- "Left review comments" (`reviewed`) is dropped: the comments themselves are entries.
- "Resolved all threads" is dropped: it repeats the last thread's own resolve at the same second (measured).

## 3. The read (Rust, slice `mr-activity-rust`)

### 3.1 Data structures first

```rust
// crates/merge-requests/src/activity.rs  (pub use in lib.rs)
pub const ACTIVITY_BATCH: usize = 10;          // set by step 1's measurement: 10, else 5, else 3
pub(crate) const ACTIVITY_PAGES: u32 = 10;     // per merge request; more → that row Failed

pub struct RowActivity { pub iid: MergeRequestIid, pub answer: ActivityAnswer }      // Serialize, Type, camelCase

#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ActivityAnswer {
    Read { entries: Vec<ActivityEntry> },       // the person's, in no promised order
    GlabMissing,
    NotLoggedIn { detail: String },
    Failed { message: String },
}

pub struct ActivityEntry { pub at: String /* GitLab's ISO 8601, as sent */, pub what: Activity }

#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Activity {
    Commits { count: u32, titles: Vec<String> },    // count from "added N commit(s)", titles of the listed new ones
    Comment { role: CommentRole, place: DiscussionPlace, text: String /* raw body */, page: Option<WebPage> },
    Resolved { place: DiscussionPlace, page: Option<WebPage> },
    Approved, Unapproved, RequestedChanges,
    MarkedReady, MarkedDraft,
    EditedTitle, EditedDescription,
    Reviewers { text: String },                     // GitLab's sentence, as sent
    Assignees { text: String },
    Labels { added: Vec<String>, removed: Vec<String> },
}

#[serde(rename_all = "camelCase")]
pub enum CommentRole { Started, Replied }

pub struct ReadActivity { pub rows: Vec<RowActivity>, pub pages: Vec<WebPage> }   // not serialized

pub fn read_activity(repository: &GitLabRepository, glab: Option<&Glab>, username: &str,
                     iids: &[MergeRequestIid]) -> ReadActivity;
pub fn unread_activity(iids: &[MergeRequestIid], message: &str) -> Vec<RowActivity>;
```

`DiscussionPlace` and `WebPage` are the existing types (`discussions.rs:115-126`, `lib.rs`). An entry has no
`Person`, because every entry is the asked person's. So the reply offers **no picture**. The box header's picture is
the menu line's, already offered by the list or the discussions read (RK53).

The query, one line (`query.rs`, beside `discussions_query`):

```
query MergeRequestActivity($fullPath: ID!, $iids: [String!], $first: Int!, $notesAfter: String, $labelsAfter: String) {
  queryComplexity { score limit }
  project(fullPath: $fullPath) { mergeRequests(iids: $iids, first: $first) { nodes { iid
    notes(first: 100, after: $notesAfter) { pageInfo { hasNextPage endCursor } nodes {
      system systemNoteMetadata { action } author { username } body createdAt url
      position { filePath newLine oldLine } discussion { id resolvedAt resolvedBy { username } } } }
    resourceLabelEvents(first: 100, after: $labelsAfter) { pageInfo { hasNextPage endCursor } nodes {
      action createdAt user { username } label { title } } } } } } }
```

It asks fewer fields than the measured 137-of-200 query (no `name`/`avatarUrl`, no merge request `createdAt` or
`author`), so its score is ≤ 137 [INFERENCE; step 1 measures it].

### 3.2 Rules of the read

1. **The batch.** It covers the first `ACTIVITY_BATCH` distinct iids in the asked order, and is nothing (no glab
   run) for none. The batch cut is shared with the discussions read: `discussions.rs` `batch` becomes `pub(crate)
   fn first_distinct(iids, count)`.
2. **Failures.** glab missing → each row `GlabMissing`. `logged_in_project` refused → each row `NotLoggedIn` or
   `Failed` (a `From<ProjectRefusal>` as for discussions). The batch call failing or GraphQL `errors` → each row
   `Failed` with GitLab's first error, going through `repository.refusal(glab, message)` as `discussions.rs` does
   (RK75). An iid the answer does not name → that row `Failed`, with the discussions read's words.
3. **Later pages.** A merge request whose notes or label events have `hasNextPage` is asked alone (`-F iids=[<iid>]
   -F first=1`).
   - `-f notesAfter=<endCursor>` is sent only while its notes are unfinished, and `-f labelsAfter=<endCursor>` only
     while its label events are unfinished.
   - The answer of a connection already finished is ignored: it starts over without a cursor, so it would
     duplicate.
   - At most `ACTIVITY_PAGES` calls per merge request; more → that row `Failed` ("more than 1,000 notes"). A failing
     later page or a missing `endCursor` fails that row alone.
4. **The person's entries.** A note's or event's user is compared with `username` exactly.
   - A non-system note by the person → `Comment`:
     - `role`: `Started` when it is the first non-system note of its `discussion.id` in this read, else `Replied`.
     - `place`: the discussion's first non-system note's `position`, as `turn.rs` `place_of` does.
     - `page`: `WebPage::note` of the note's `url`, added to `pages`.
   - A discussion whose `resolvedBy.username` is the person → one `Resolved` at `resolvedAt`, with the first
     non-system note's place and page (page added to `pages`).
   - A system note by the person, by `systemNoteMetadata.action`:
     - `commit` → `Commits`, parsed per rule 5.
     - `approved` → `Approved`; `unapproved` → `Unapproved`; `requested_changes` → `RequestedChanges`.
     - `title`, its body exactly `marked this merge request as **ready**` → `MarkedReady`.
     - `title`, its body starting `marked this merge request as **draft**` → `MarkedDraft`.
     - any other `title` → `EditedTitle`.
     - `description` → `EditedDescription`.
     - `reviewer` → `Reviewers { text: body }`; `assignee` → `Assignees { text: body }`.
     - Every other action, or none, is dropped.
   - Label events by the person with the same `createdAt` → one `Labels`. Titles are kept in GitLab's order, `ADD` in
     `added` and `REMOVE` in `removed`. A null `label` is skipped, and an empty group is dropped.
5. **Commits.**
   - `count` comes from the first line `added <N> commit` / `commits`. A first line that does not read that way drops
     the note (counted in the log, never logged as text).
   - `titles`: each `li` of the body's HTML (`dom_query`, already a dependency) whose text is `<id> - <title>`, where
     `<id>` is 7–40 hex digits. A range id (`a...b` or `a..b`) is a summary line, not a commit. `dom_query` decodes
     the escaped titles.
6. **Logging.** One `info` line per call: asked, answered, failed, queries, entries, dropped notes, the batch's
   `queryComplexity`. Never a name, a body or an address (as `discussions.rs` `log_read`).

### 3.3 The shell and the IPC (`skill://ipc-contract`)

- `read_activity(username: String, iids: Vec<MergeRequestIid>) -> Vec<RowActivity>`, async on a `blocking_reply`
  worker, beside `read_discussions` (`src-tauri/src/merge_requests.rs:326-340`). Binding: `readActivity(username,
  iids)`.
- `merge_requests/activity.rs` `activity_reply`:
  - no project → `unread_activity(iids, NO_PROJECT)`;
  - else `read_activity`, then `offer(state, read.pages, Vec::new())` **before** the rows are returned (RK53, RK60),
    then the rows.
- `IpcError` only `WorkerStopped`. This is a new command with new DTOs, so it needs plan row #212 (IPC9).

### 3.4 Fake glab (question 5)

- `scripts/fake-glab/glab` `graphql()` gains a `case` arm before the `iids` route, as the links lookup has
  (`:177-182`). A `query` starting `query MergeRequestActivity` answers `graphql-activity-<iids>` (the `iids` field
  without quotes, brackets or spaces, commas as `-`).
  - `-notes-<notesAfter>` is appended for a field `notesAfter`, then `-labels-<labelsAfter>` for a field
    `labelsAfter`.
  - It is documented as one row in `tests/glab/README.md`'s table.
- Scenario `tests/glab/mr-activity/`:
  - `merge-requests/`'s project and login, user `sam`, one list page (!110–!104).
  - The batch file covers the following, with bodies copied from the measured shapes (full and 7-digit ids, a "2
    earlier commits" `li`, a "1 commit from branch" `li`, HTML-escaped titles):
    - every kept kind, for sam, anna and ben;
    - every dropped kind (`outdated`, `cross_reference`, `duo_agent_started`, "resolved all threads",
      `systemNoteMetadata: null`, a `reviewed` note);
    - a reply in anna's thread by sam;
    - a thread started by ben and resolved by sam;
    - a label group of two events at one second, plus a lone label event at another second;
    - a deleted label (`label: null`);
    - a commit note by ben on sam's merge request.
  - !109 has a second notes page, and its label events finish on the first page.
  - !107 is absent from the answer.
  - `graphql-activity-104.err` / `.exit` fail before any answer.
  - Times run from 2026-09-20 to 2026-12-30. With "Last 365 days" the real app shows every entry until 2027-09;
    with "1 week" it shows none.

## 4. When it reads (question 3)

State lives in `ui/mergeRequestActivity.ts`, one owner, created in `ui/mergeRequests.ts` `createState`.

```ts
type Stored = { choice: ActivityChoice | null };   // the one writer of the localStorage key
type Cache = {                                     // shallowRef, replaced whole on each change
  generation: number;                              // + 1 on a person change, Off, and a list refresh
  username: string | null;                         // the person the entries are for
  entries: ReadonlyMap<MergeRequestIid, ActivityLoad>;
};
type ActivityLoad =
  | { kind: "loading" }                                         // only the call in flight
  | { kind: "read"; entries: readonly ActivityEntry[] }
  | { kind: "refused"; answer: Exclude<ActivityAnswer, { kind: "read" }> }
  | { kind: "failed"; cause: ProblemCause };
```

- **Rows to read.** These are the shown rows (`shownRows`: filters and search applied, rule 5) that have no entry in
  the cache, in shown order, top first. One call is in flight at a time. Each call sends up to `ACTIVITY_BATCH` of
  them. The Rust answer is a prefix: rows it did not answer lose `loading` and are asked in the next round.
- **Filter or search change.** `shownRows` changes, so only rows without an entry are asked. Rows already read keep
  their entries (rule 5).
- **Range change.** No read. The read holds all of the person's entries on each row (the range does not change the
  cost, §1.3), and the window filters them locally by the range. It keeps one read for the longest range, as
  question 3 prefers.
- **Person change and Off.** A person change bumps the generation and empties the cache. An answer that settles
  under an older generation is dropped (RK85). Off also clears the stored choice.
- **Refresh.** `ListState.rowsReplaced` (`mergeRequests.ts:205-211`) also calls `activity.rowsReplaced()`. That
  bumps the generation, empties the cache, and the shown rows are read again (rule 6). The list load already ran
  `askGitLabAgain` (RK75), so activity does not ask again.
- **"Me" before the list answers.** `me` is null, so nothing is asked until it is known.
- **Failure.** A row's failure stays until Refresh, a person change, or Off and on again. The button names the first
  failed shown row and why. Rows already read keep their dots (rule 6).
- **Logging.** `mergeRequests.activity_read { asked, answered, failed, ms }`. Counts only.

The core logic (`mergeRequests/internal/activity.ts`, framework-free, PM3: imports no other `src/` module, generic
over the entry type):

```ts
export type ActivityRange =
  | { readonly kind: "weeks"; readonly count: 1 | 2 | 3 | 4 }
  | { readonly kind: "months"; readonly count: 1 | 2 | 3 }
  | { readonly kind: "days"; readonly count: number };     // 1–365 whole days: built only by daysRange
export type ActivityChoice = { readonly person: ReviewFor; readonly name: string | null; readonly range: ActivityRange };
export const ACTIVITY_RANGES: readonly ActivityRange[];    // 1–4 weeks, 1–3 months, in menu order
export const FIRST_RANGE: ActivityRange;                   // 1 week (rule 2's first pick)
export const MAX_DAYS = 365;
export function daysRange(typed: number): ActivityRange | null;
export function rangeMs(range: ActivityRange): number;      // n × 7 × 24 h | n × 30 × 24 h | n × 24 h
export function sameRange(a: ActivityRange, b: ActivityRange): boolean;
export function timeline<E extends { readonly at: number }>(entries: readonly E[], now: number,
  range: ActivityRange): readonly E[];                     // at ≥ now − rangeMs, newest first, stable
export function activityFrom(stored: unknown): ActivityChoice | null;
export function storedActivity(choice: ActivityChoice): StoredActivity;
```

- **The range's ends.** An entry is inside when `now − rangeMs(range) ≤ at`. An entry newer than `now` (GitLab's
  clock ahead) is inside.
- **A month is 30 × 24 h.** This applies rule 2's "last 2 weeks = the last 14 × 24 hours" to months, and matches
  `relativeTime.ts` `MONTH_30_DAYS_MS`. It is visible to the user: "1 month" on 31 March reaches back to 1 March.
- **The stored form.**
  `{ [repository]: { person: "me" | "user:<username>", name?: "<display name>", range: "1w"…"4w" | "1m"…"3m" | "<n>d" } }`.
  - The person words are `stored.ts`'s (exported, not copied).
  - `name` is kept so the tooltip can name the person before any row is listed.
  - An unreadable entry reads as Off.
  - The entry is removed on Off.
  - Clear filters never touches the key (rule 2).
  - An older yamt never reads the key, so RK55 and RK62 are untouched.

## 5. The window (question 4)

- **The picker** (`ui/MergeRequestActivityMenu.vue`):
  - An icon button with Lucide `activity` and no text. It sits in the filter row right after review mode (which only
    shows under "Load fully"), before Clear filters.
  - It is the fourth opener of the bar's one `useHoverMenu` (`MenuFor` gains `"activity"`, plan #155: one menu open
    by construction).
  - While on: `border-primary` (as review mode, #209), with its tooltip and `aria-label`.
  - While reading: `LoaderCircle animate-spin` and `aria-busy`.
  - Failed: the icon in `text-problem-error`.
  - The menu is `MergeRequestMenu.vue`. Its narrowing box filters the people, as the Discussions view's menu does.
  - Menu contents, in order:
    - a "Person" group of `menuitemradio` lines (picture and label, the chosen one checked; personLines: "Me" first,
      then by name);
    - a "Range" group of `menuitemradio` (1 week … 3 months);
    - a "Last [N] days" item holding a number field (1–365, `aria-invalid` outside that; Enter or a click on the item
      applies it; Arrow Up/Down stay in the field);
    - "Off".
  - The range items are disabled while Off: they need a person.
  - A pick keeps the menu open, so person and range can both be set. Escape, a click outside, or leaving a
    hover-opened menu closes it, as the other filter menus do.
- **The dot's fixed place.**
  - It is a `w-4` slot at the row's left edge, before the author's picture (`MergeRequestRow.vue`, the first child
    of the row's `flex`). This is where mail lists put the unread dot. The slot exists on every row while activity
    is on, so rows without a dot keep their columns aligned. It is absent while Off, so no space is spent then.
  - The dot is a `button` (`data-row-control`, `@click.stop`, `aria-haspopup="dialog"`, `aria-label` "Anna Berg's
    activity on this merge request"). It holds a `size-4` circle of `bg-activity/30` behind a `size-2` circle of
    `bg-activity`. It is static, with no animation (rule 3, plan #51).
- **The hover box** (`ui/MergeRequestActivityDot.vue`, `useHoverBox` as `MergeRequestLinks.vue` uses it):
  - The header holds the picture (`MergeRequestPicture` of the menu line's person, or none), the name and the range
    words.
  - Then entries, newest on top (`ui/MergeRequestActivityEntry.vue`). Each shows the kind's icon, the words,
    `agoText(at, now)` with `dateTimeText(at)` (`DD.MM.YYYY, HH:MM`) on hover, and:
    - for a comment, its first lines (`noteExcerpt`, `discussions.ts:238`) as plain text (RK60);
    - for commits, their titles, and "and N more" when `count > titles.length`.
  - A comment or resolve with a page is a button: `openPage("discussion", page)`.
- **The yellow.**
  - A new token `--color-activity` goes into `style.css` `@theme` (yamt Dark) and into each of the nine theme
    files, as every token is required in every block (`frontend/scripts/themes.ts` `missing-token`).
  - Each value is the theme's own yellow (source comment as the file does): the ANSI yellow source value, before
    its 4.5:1 lowering.
    - Dark themes use it as is, for example yamt Dark and WebStorm Dark `#e5bf00`, VS Code Dark `#f5f543`.
    - Light themes lower it only as far as **3:1** over `--color-panel`, the WCAG 1.4.11 non-text minimum. The
      light-theme ANSI yellows at 4.5:1 are brown (`#7b6948` Zed Light).
  - `frontend/scripts/contrast.ts` gains rule `activity-contrast` (≥ 3:1 over the block's panel), with a failing-path
    test (RK86).
- **Icons** (Lucide, static imports):

  | entry | icon |
  | --- | --- |
  | opened | `git-pull-request` |
  | commits | `git-commit-horizontal` |
  | started a comment | `message-square` |
  | replied | `message-square-reply` |
  | resolved | `circle-check` |
  | approved | `thumbs-up` |
  | revoked | `thumbs-down` |
  | requested changes | `circle-x` |
  | ready | `badge-check` |
  | draft | `file-pen-line` |
  | title | `pencil` |
  | description | `file-text` |
  | reviewers | `users-round` |
  | assignees | `user-round-plus` |
  | labels | `tag` |

- **Words** (`ui/mergeRequestActivityText.ts`). No separator characters (VU18).

  | place | words |
  | --- | --- |
  | button, while off | "Show one person's activity" |
  | button, while on | "Activity of Anna Berg, last 2 weeks" / "Your activity, last 2 weeks" |
  | button, while reading | "…: 3 of 12 merge requests read" |
  | button, failed | "… !640 was not read: <why>." (no tail: the reason already says what to do, #2722) |
  | range words | "last week", "last 2 weeks", "last month", "last 3 months", "last 24 hours", "last 10 days" |
  | menu | "1 week" … "3 months", "Last", "days", "Off", group names "Person", "Range" |

  Entry words:

  | entry | words |
  | --- | --- |
  | opened | "Opened the merge request" |
  | commits | "Added 3 commits" / "Added 1 commit" |
  | comment | "Commented on src/board/card.ts:12" / "Commented on Overview" / "Replied on …" |
  | resolved | "Resolved a thread on …" |
  | approvals | "Approved", "Revoked approval", "Requested changes" |
  | draft state | "Marked as ready", "Marked as draft" |
  | edits | "Edited the title", "Edited the description" |
  | people, labels | GitLab's own sentence for reviewers and assignees; "Labels: added ui, frontend; removed bug" |

## 6. Options

### A. A separate per-row notes read, filtered to the person in Rust, with its own queue in the window (recommended)

| | |
| --- | --- |
| Data structures | §3.1 (Rust), §4 (window cache, core range types) |
| Rust files | new `activity.rs` and `activity/**`; `query.rs`; `discussions.rs` (`first_distinct` only); `lib.rs` |
| Shell files | new `merge_requests/activity.rs`, `merge_requests.rs`, `commands.rs` |
| Fake glab | `scripts/fake-glab/glab`, `tests/glab/mr-activity/` |
| ipc | `activityDomain.ts`, `MergeRequestSource.ts`, `tauriMergeRequests.ts`, `fixtureMergeRequestActivity.ts`, `fixtureMergeRequests.ts` |
| core | `activity.ts`, `stored.ts` export |
| state | `ui/mergeRequestActivity.ts`, `mergeRequests.ts`, `mergeRequestPersonView.ts` (the writers' export), `problem.ts`, `problemText.ts` |
| window | three components, `MergeRequestRow.vue`, `MergeRequestsView.vue`, the words, `style.css` and themes, `contrast.ts` |
| Visions | 2: one owner per fact; opened from the row; its own storage key, so Clear filters cannot be a second writer. 4: `Activity` is a sum type with no optional bag. 3: the contrast rule, fake-glab tests. 1: the read is one module named for what it reads. |
| Risks | the batch time for busy rows, unmeasured (§1.3; step 1 sets the batch); `resourceLabelEvents` absent on an older GitLab fails the read with GitLab's words (as `search_people`'s older-GitLab case); the commit-body parser follows GitLab's text, which GitLab itself depends on (`READY_NOTE`, "Other code finds these notes by their text") |
| Tests | Rust: kind table, commit parser, label grouping, comment role, resolve, pages, follow-up cursors and the ignored finished connection, fake-glab end to end, shell command, page offered then opened. TS: core ranges, both ends, stored round trip, newest first; state: shown rows only, prefix re-ask, filter change asks nothing new, person change drops a late answer, Refresh re-reads, Clear filters keeps; window: dots, box order, words, screenshots |
| Cost | ~25 Rust files and ~1,300 lines with tests; ~20 TS files and ~900 lines; ~22 window files and ~900 lines |

### B. Carry everything in the discussions read and queue; derive the timeline in the window

| | |
| --- | --- |
| Data structures | `RowDiscussions` grows `system: Vec<SystemNote>`, `resolved: Vec<ResolvedThread>`, `labels: Vec<LabelEvent>`, and every note's time and author for every person |
| Files | `discussions.rs`, `turn.rs`, `answer.rs`, `query.rs`, the discussions queue (`mergeRequestDiscussionQueue.ts`, `mergeRequestDiscussions.ts`), the box, person view and review order consumers, plus the window as in A |
| Visions | 5: one read |
| Against | Vision 2: one answer with two meanings; the box, the person view and review order all re-type. Vision 1: the turn rule's data mixed with every system note (RK61's exact failure). The setting "Off"/"lazy" would have to be overridden for activity, a second rule on the queue. The query is already at 19.7–23.5 s for 10 busy rows, and label events would add to it. Every person's notes cross the IPC, not one person's. |
| Cost | more files touched than A (every consumer of `OpenDiscussion`), and RK61, RK63, RK72 and RK77 re-proved |

### C. The person's events plus a branch-to-merge-request map

| | |
| --- | --- |
| Data structures | `PersonEvent { at, action, project_id, target_iid?, push_ref?, commit_count, commit_title? }`, mapped to rows by iid or by `sourceBranch` |
| Files | new `person_events.rs` (REST `users/:username/events --paginate`), `query/rest.rs`, the window as in A |
| Visions | 5: one call per person, few pages |
| Against | It fails rule 4 (measured): no resolve, ready/draft, edits, reviewers, assignees or labels; replies missing (`DiscussionNote`); a fork's pushes carry the fork's project; one commit title per push; `after` drops a whole day (the range is 24-hour periods). |
| Cost | the smallest Rust (~8 files), but the rule is not met |

**Recommendation: A.** It is the only option that meets rule 4 with every kind GitLab records, and keeps rule 5's
per-row reads. The discussions read keeps its single meaning. Its cost:

- one new IPC command and one plan row;
- one new storage key;
- one new colour token in ten theme blocks;
- one note-body parser tied to GitLab's English sentence texts (the same texts GitLab's own code finds notes by);
- a glab run per 10 shown rows: up to ~80 for a full 500-row list of a project as busy as gitlab-org.

## 7. Proposed decision record row and risks (for the orchestrator, DR5)

**#212** | **One person's recent activity: a dot on each merge-request row, from each shown row's notes and label events**
(owner 2026-12-31, request `docs/slices/request-mr-activity.md`; design `briefs/mr-activity-design.md` option A).

- **The read.** `read_activity(username, iids)` reads each shown row's notes (system notes included) and label events
  through GraphQL `MergeRequestActivity`, in batches of `ACTIVITY_BATCH`, one call at a time. Rust keeps the person's
  entries, and pages are offered before the reply.
- **Kinds.** Opened (the row's own author and time); commits (the pusher's "added N commits" note, count and up to
  ten titles); comment or reply (started or replied, place, raw text, page); resolved (`resolvedBy`/`resolvedAt`);
  approved, revoked, requested changes; marked ready or draft; edited title or description; reviewers and assignees
  (GitLab's sentence); labels (events grouped by second). "Reopened a thread" is not shown: GitLab records no
  unresolve.
- **The window.** It filters the entries by the range locally: weeks are 7 × 24 h, months 30 × 24 h, days 24 h;
  inside when `now − range ≤ at`.
- **When it reads.** Only rows without an entry are asked: a filter change asks only new rows; a range change asks
  nothing; a person change, Off and a list Refresh empty the cache under a new generation, and a late answer is
  dropped.
- **Storage.** `yamt.mergeRequests.activity` per repository, `{ person, name?, range }`, absent while Off; Clear
  filters never touches it.
- **Looks.** The picker is the filter bar's fourth hover-menu opener (Lucide `activity`). The dot sits in a fixed
  `w-4` slot at the row's left edge, there only while on. The box uses `useHoverBox`. The colour is
  `--color-activity` per theme, ≥ 3:1 over the panel (`contrast.ts`).

Rejected alternatives and why:

- the person's events (fail rule 4: no resolve, ready/draft, edits, people, labels or replies; a fork's pushes
  elsewhere);
- carrying it in the discussions read (two meanings in one answer; the setting's lazy/off rule; already 19.7–23.5 s
  per 10 busy rows);
- reading only the range (`notes` has no date argument, so it costs the same);
- the yellow as `--color-problem-warning` (orange in three light themes, and a warning is not an update);
- the dot on the author's picture (that already means the author);
- a range pick while Off choosing "Me" (a guess).

Visions: 2, 4, 3, 1.

Proposed risk rows (the curator assigns the numbers; RK84–RK86 are the next free ones):

| id | risk | owner | proving test |
| --- | --- | --- | --- |
| RK84 | an activity entry with the wrong doer or kind: someone else's note or event kept; a summary `li` ("earlier commits", "from branch", a range) counted as a commit; "resolved all threads" shown beside the thread's resolve; a label group merged across users or seconds; a finished connection's restart read twice; a reply shown as a started thread | `yamt-merge-requests` `activity.rs`, `activity/entries.rs`, `activity/commits.rs` | `only_the_persons_notes_and_events_are_kept`, `summary_lines_are_not_commits_and_titles_are_unescaped`, `resolved_all_threads_is_dropped`, `label_events_group_by_user_and_second`, `a_finished_connection_is_not_read_again`, `a_reply_in_anothers_thread_is_replied` |
| RK85 | activity shown for the wrong person or range: a late answer for an old person, generation or list applied; a row outside the shown rows read; a row read again on a filter or range change; an end of the range off by one; a month other than 30 × 24 h; Clear filters ending activity | `mergeRequests/internal/activity.ts` (`timeline`, `rangeMs`, `daysRange`) + `ui/mergeRequestActivity.ts` (the generation, the cache) | `an_entry_at_the_start_of_the_range_is_inside_and_one_ms_older_is_not`, `a_month_is_thirty_days_of_24_hours`, `a_late_answer_for_the_previous_person_is_dropped`, `a_filter_change_asks_only_rows_never_read`, `a_range_change_asks_nothing`, `clear_filters_keeps_the_activity` |
| RK86 | the activity dot unreadable in a theme | `src/style.css` + `src/themes/*.css` `--color-activity`; `frontend/scripts/contrast.ts` | `activity_below_three_to_one_over_the_panel_is_reported` |

Rows this feature touches without changing their rule:

- RK53: no picture is offered; pages are offered before the reply.
- RK60: a comment opens only its `WebPage::note`; the excerpt is plain text through `noteExcerpt`.
- RK75: Refresh's list load asks again, and activity never does.

## 8. Slices

| # | brief | owns | needs |
| --- | --- | --- | --- |
| 1 | `mr-activity-rust.md` | the Rust read, the shell command, the fake glab and its scenario | — |
| 2 | `mr-activity-state.md` | ipc (domain, sources, fixture), the core, the state | 1 + the orchestrator's `just bindings` |
| 3 | `mr-activity-window.md` | the components, the row and page wiring, the words, the colour token and its detector, screenshots | 2 |
| V | `mr-activity-verify.md` | read-only final run | 3 + the docs keeper |

Slices 2 and 3 cannot start before the generated `RowActivity` exists (PM4: `bindings.ts` is generated only from
slice 1's Rust). Slice 3 imports slice 2's state API. So the build is sequential, with one implementer at a time.

The docs keeper, once, after slice 3, updates:

- architecture §3.5 (`read_activity`), §3.9 (the read), §4 (the command), §5.1 (the state table row);
- `skill://ipc-contract` (the command line and `MergeRequestSource.readActivity`);
- `skill://project-map` `tree.md` (every new file) and `state.md` (the cache, the stored choice);
- risk register rows RK84–RK86, and plan #212.
