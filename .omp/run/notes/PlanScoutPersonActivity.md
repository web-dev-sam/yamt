# PlanScoutPersonActivity — facts for request-mr-activity.md (base cc3472d2)

I collected the facts for all five questions. Repo facts come from the code with `path:line`. GitLab facts come from docs.gitlab.com, plus GitLab's own source where the docs could not be searched. I ran no glab calls, so no call count or time below is measured; anything not checked is marked **[unverified]** or **[INFERENCE]**.

## 1. The person Discussions view

**How it is reached**
- The "Discussions" button sits in the page header, between the title and Refresh, not in the filter row (`frontend/src/ui/MergeRequestsView.vue:179-191`). Its label and tooltip are `PERSON_VIEW = "Discussions"` and `PERSON_VIEW_TIP` (`mergeRequestsText.ts:75-76`).
- It is a toggle (`aria-pressed`). It is disabled when no rows are shown and the view is closed.
- `discussionsPressed` saves the list's `scrollTop`, then calls `requests.openPersonView()`; pressed again, it calls `leavePersonView()` (`MergeRequestsView.vue:145-162`). Leaving restores the scroll and focuses the button again.

**How it swaps the row list**
- One `v-else-if` chain: `waiting` → `empty` → `<MergeRequestPersonView v-else-if="viewShown">` → the row list (`MergeRequestsView.vue:291-293`).
- `viewShown` is `personView.value !== null` (`:99`).
- The header, the filter row, the search and the description panel stay. Plan #194 records this as decided: "only the row list is swapped, filters and search narrow the view live" (`docs/plan.md:226`).

**Where the state lives**
- `frontend/src/ui/mergeRequestPersonView.ts` `createPersonView` (`:273-298`) keeps one `shallowRef<Open | null>`, where `Open = { person: Viewer, held, order }` (`:79-83`).
- `personView` is computed from that ref plus the shared discussion queue; the result type is `PersonViewShown` (`:36-50`).
- The actions are in `actionsOf` (`:236-271`): `openPersonView` (the person starts as the slice's `viewer`), `pickPerson`, `expandEntry`, `collapseEntry`, `retryRow`, `refreshPersonView`, `leavePersonView`.
- Store wiring is `ui/mergeRequests.ts:251-261` `personViewOf`. It is spread into `MergeRequests` (`:270, :288`). `state.viewReplaced` is the view's hook into a list refresh (`:110-111, :219`). `close()` leaves the view (`:240-247`).
- `Viewer` is `{kind:"me", username} | {kind:"person", username, name}` (`mergeRequests/internal/discussions.ts:38-40`).

**Which people the menu offers, and from what**
- Core `personLines` (`mergeRequests/internal/personDiscussions.ts:126-160`): "Me" first, then each username once, sorted by display name.
- The people come from `peopleOnRow` of the shown rows — author, assignees, reviewers, `approvedBy` (`internal/suggestions.ts:21-28`) — plus every writer of the read discussions (`mergeRequestPersonView.ts:147-160`).
- So the menu only offers people seen on the currently listed open merge requests.
- `MergeRequestPersonPicker.vue` renders it (its own `useHoverMenu<"person">` over `MergeRequestMenu.vue`) and emits `pick`.
- `MergeRequestPersonMenu.vue` is unrelated: it is a one-item "More" dropdown (`useDropdownMenu`).

**What is view-specific vs shared**
- Data scope: the view only sees `shownRows`, i.e. the open-merge-request list after filters (`mergeRequestPersonView.ts:89-95`, `mergeRequestsShown.ts:137`).
- Loading: it pulls discussions through the shared `DiscussionQueue` (`wantRows`/`retryRows`/`reloadRows`/`viewLeft`/`boxClosed`, `mergeRequestDiscussions.ts:121-162`). A watch asks every shown row that has open discussions (`mergeRequestPersonView.ts:188-201`).
- Threads: expansion uses the shared `Threads` (`expandThread`/`collapseThread`).
- Specific to this view: `Open`, the grouping (`personEntries`), `keptInPlace` ordering, the status text, `MergeRequestPersonView.vue` / `MergeRequestPersonEntry.vue` / `MergeRequestWriters.vue`.
- Shared and reusable: the picker component (generic over `PersonLine<Person>`), `personLines`, `MergeRequestPicture.vue`, the queue, the threads, `askAgain`.
- Plug-in point: the only switch is the single `viewShown` boolean and one `aria-pressed` button. There is no view enum today.

## 2. How Rust talks to GitLab

**The glab runner**
- `crates/gitio/src/glab.rs`: `Glab::run(cwd, args, stdin)` (`:76-104`), with `get` / `post` / `send` (`--include` → `HttpAnswer`).
- It sets `NO_COLOR=1` and `GIT_TERMINAL_PROMPT=0`. Each call has a 20 s deadline, `GLAB_TIMEOUT` (`:14`).
- On failure, `Err` is glab's last stderr line.

**GraphQL vs REST**
- Reads are GraphQL: `glab api graphql -f query=… -f fullPath=…` (`crates/merge-requests/src/query.rs:121-138, 183-206`).
- Mutations use a JSON body: `GRAPHQL_BODY_ARGS = api graphql --input -` (`:48`).
- REST is used for writes, drafts and markdown (`query/rest.rs`). Routes are `projects/<full path with "/" as %2F>/merge_requests/<iid>` (`rest.rs:7-10`). `draft_notes_args` uses `glab api --paginate` (`rest.rs:27-30`).

**How the project is identified**
- `project.rs` `logged_in_project`: the remembered project, else `glab auth status` then `glab api projects/:fullpath` (`:15, :104-120, :169-181`).
- It keeps only `full_path`, `web_path` and `web_origin` (`:32-41`). There is no numeric project id or user id.

**The list query**
- `mergeRequests(state: opened, sort: CREATED_DESC, first: $first, after: $after)` (`query.rs:99`). It asks open merge requests only.
- `PAGE_SIZE = 100`, `MAX_MERGE_REQUESTS = 500` (`lib.rs:87-89`), so at most 5 pages (`list.rs:13`). It then ends `ListEnd::Cut { limit: 500 }` (`list.rs:110-114`).
- Complexity was 172 of 250 (comment at `query.rs:80-84`).

**Pictures (RK53)**
- `picture.rs` `avatar_source` (`:131-149`) only accepts uploaded avatars on the project's origin, or Gravatar.
- `fetch_picture` (`:190-217`): an upload tries the uploads API route first, then the web address on 403/404.
- Size caps: `MAX_PICTURE_BYTES` 1 MiB, `MAX_UPLOAD_BYTES` 10 MiB.
- RK53 (`.omp/skills/risk-register/SKILL.md:67`): never fetch an address GitLab did not list; the token never goes to another host; uploads are fetched with the login only on `https://gitlab.com`.
- The shell's `offer` / `pictures.offer` must record pictures and pages before the reply reaches the window (`src-tauri/src/merge_requests.rs:113-129`).

**The fake glab**
- `scripts/fake-glab/glab` is a POSIX shell script. It reads the scenario folder `$YAMT_FAKE_GLAB`, counts posts in `$YAMT_FAKE_GLAB_STATE`, and logs to `$YAMT_FAKE_GLAB_LOG`.
- GraphQL routing is in `graphql()` (`:186-221`), by fields: a `query` starting `query MergeRequestLinks` → `graphql-links-<iids0>`; `iids` → `graphql-discussions-<iids>[-after-<cursor>]`; `search` → `graphql-people-<text>`; `query MergeRequestDescription` + `iid` → `graphql-description-<iid>`; `iid` → `graphql-merge-request-<iid>`; anything else is a list page `graphql-page-<n>` (cursor `page-<n>`).
- REST routing is a `case "$method $endpoint"` (`:323-347`). An unknown route answers 404.
- Adding a route means adding a `case` arm, or a `field query` prefix match in `graphql()`, plus a row in `tests/glab/README.md:43-50`.
- `--paginate` is accepted and ignored (`:305`). The `-f`/`-F` fields are collected (`:297-301`).
- Rust tests use `crates/merge-requests/tests/fake_glab/mod.rs`. The browser has a separate fixture source (`frontend/src/ipc/fixtureMergeRequests.ts`, `?mr=` scenarios).

## 3. Reusing the existing discussions read

**What the query asks**
- `MergeRequestDiscussions` (`query.rs:140-160`) asks, for every note: `system`, `author { username name avatarUrl }`, `body`, `bodyHtml`, `createdAt`, `lastEditedAt`, `url`, `position`.
- Batch `iids`, up to `DISCUSSION_BATCH = 10` merge requests per call (`discussions.rs:38`).
- Up to 100 discussions per page, at most 10 pages (`discussions/pages.rs:7`). More than 200 notes in one discussion fails the row (`turn.rs:31-43`).

**What reaches the window**
- `open_notes` keeps only `resolvable && !resolved` discussions (`discussions/turn.rs:16-29`). Resolved threads and non-resolvable comments are dropped.
- `person_notes` drops system notes (`:39-42`). So "approved this merge request" and "added N commits" system notes are thrown away **[INFERENCE]**.
- `OpenDiscussion` carries `first: FirstComment { createdAt, body: Description }` — the first comment's HTML reduced by `described_on`, as plan #193 says (`discussions.rs:82-104`).
- `earlier: Vec<TurnComment>` carries author and mentions, but **no time and no text** (`:107-114`).
- `last: DiscussionNote` carries author, `createdAt`, text and page (`:132-145`).
- So times exist only for the first and last note of each discussion; the authors of the notes between have no times.

**Merged or closed merge requests**
- The query uses `mergeRequests(iids: $iids, first:)` with no `state` argument (`query.rs:146`).
- GitLab's resolver applies no state filter when `state` is absent **[INFERENCE from `shared_filter_arguments.rb:77`]**.
- So merged or closed iids can be asked. But the frontend only asks iids from `shownRows`, which are open.

## 4. GitLab APIs for one person in one project

**REST events** — https://docs.gitlab.com/api/events/
- `GET /projects/:project_id/events` filters: `action`, `target_type` (`design, issue, merge_request, milestone, note, project, snippet, user, wiki`), `before`, `after`, `sort`. It has **no author filter**.
- Project events use UTC day boundaries.
- `GET /users/:id/events` (id or username) takes the same filters plus `page` / `per_page`. It has **no `project_id` filter**; each event carries `project_id`. It uses instance-timezone day boundaries.
- The doc says this endpoint "Does not return events associated with epics or merge requests". That contradicts its own `target_type=merge_request` value; **[unverified]**.
- `before` and `after` take `YYYY-MM-DD` and **both exclude the named day**. A timestamp's time of day is ignored.
- "GitLab filters events by visibility after pagination, so a page can be empty even when later pages contain events". Follow the `Link rel="next"` header until there is none.
- **Notes:** "Some merge request notes may instead use the `DiscussionNote` type. This target type is not supported by the API." So thread replies may be missing (also https://docs.gitlab.com/api/discussions/ line 351).
- A note event has `note { id, body, author, created_at, system, noteable_id, noteable_type, noteable_iid (project events), internal }`.
- **Push events:** `push_data { commit_count, action, ref_type, commit_from, commit_to, ref, commit_title }`. Only one title is given (the example shows one; **[INFERENCE]** the head commit's). There is no commit list.
- Bulk pushes over the push-event-activities limit give `commit_count: 0`, a `ref_count`, and null `commit_from`/`commit_to`/`ref`/`commit_title`.
- **Actions:** `approved` (MR), `closed`, `commented`, `created`, `merged`, `pushed`, `reopened`, … (https://docs.gitlab.com/user/profile/contributions_calendar/).
- **Retention:** events older than 3 years are removed, both user (same page) and project (https://docs.gitlab.com/user/project/working_with_projects/).

**Mapping a push to a merge request**
- Push events name only `ref` (the branch). To find the merge request: `GET /projects/:id/merge_requests?source_branch=<ref>&state=all` (https://docs.gitlab.com/api/merge_requests/ line 421), or GraphQL `sourceBranches:`. This is ambiguous if a branch was reused **[INFERENCE]**.

**Who added commits to someone else's merge request**
- Only push events, which carry the pusher as the event author, or the merge request's system notes ("added N commits", **[INFERENCE]**, written by the pusher) know who pushed.
- `MergeRequest.commits` / `commitsWithoutMergeCommits` give the git author and committer, and `committers` gives "Users who have added commits" (`merge_request_type.rb:356-363`). None of these give the pusher or a push time **[INFERENCE]**.

**REST merge requests list**
- `author_username`, `merge_user_username` (GitLab 17.0+), `reviewer_username`, `source_branch`, `state` (default `all`), `created_after/before`, `updated_after/before` (ISO 8601, inclusive), `scope`.
- There is no closed-by filter.
- Who closed or merged, and when: `GET /projects/:id/merge_requests/:iid/resource_state_events` (https://docs.gitlab.com/api/resource_state_events/).

**Approvals**
- REST `GET …/merge_requests/:iid/approvals` → `approved_by[].approved_at` and `.user`. All tiers; CE returns only `approved`, `approved_by`, `user_can_approve`, `user_has_approved` (https://docs.gitlab.com/api/merge_request_approvals/).
- GraphQL `MergeRequest.approvedBy` is a `UserConnection` with no time (`merge_request_type.rb:349`).

**GraphQL alternatives**
- `Project.mergeRequests` arguments (`app/graphql/resolvers/concerns/merge_requests/shared_filter_arguments.rb`): `authorUsername`, `mergedBy`, `approvedBy`, `reviewerUsername`, `iids`, `sourceBranches`, `state`, `createdAfter/Before`, `updatedAfter/Before`, `mergedAfter/Before`, `closedAfter/Before`, … There is no closed-by argument.
- `MergeRequest` fields include `mergedAt`, `closedAt`, `mergeUser`, `updatedAt`, `commitCount`, `participants`.
- `User.authoredMergeRequests` exists (`user_interface.rb:142`).
- `User.events(filter: EventFilterEnum)` returns `Event { author, action, createdAt, project, target, pushEventPayload { action, ref, commit } }` (`user_interface.rb:69-73`, `types/event_type.rb`, `types/users/push_event_payload_type.rb`).
- It has **no date or project argument**, only `filter`. This is read from master source; which GitLab version has it is **[unverified]**.
- `Note` has `system`, `systemNoteIconName`, `discussion` (`types/notes/note_type.rb`). There is no project-wide notes-by-author query **[INFERENCE: none found]**.

## 5. Rough cost (none of it measured)

**Pagination limits**
- `per_page` is at most 100 (https://docs.gitlab.com/api/rest/#pagination).
- Offset pagination stops at 50,000 by default (`offset_pagination_limit`, https://docs.gitlab.com/administration/instance_limits/), i.e. 500 pages of 100.
- On GitLab.com, results over 10,000 records drop some pagination headers, and the authenticated API limit is 2,000 requests per minute (https://docs.gitlab.com/user/gitlab_com/rate_limits/).

**Glab runs**
- yamt's glab deadline is 20 s per glab run (`glab.rs:14`). `--paginate` makes all pages one glab run under that one deadline **[INFERENCE from `glab.rs:76-104`]**.

**Estimates [INFERENCE]**

| Source | Assumption | Calls |
| --- | --- | --- |
| `/users/:id/events`, 90 days | active maintainer, ~30–80 events/day across all their projects (~2.7k–7.2k events) | ~27–72 pages, filtered by `project_id` on the client |
| `/projects/:id/events`, 90 days | busy project, ~1k events/day (no author filter, so everything is read) | ~900 pages, which passes the 50,000 offset cap |
| Discussions read for merged merge requests | N merge requests updated in range | ⌈N/10⌉ calls; busy merge requests have measured 12–24 s per 10 (`discussions.rs:34-37`) |
| `/approvals` | per merge request | 1 call each |
| `resource_state_events` | per merge request | 1 call each |
| `Project.mergeRequests(updatedAfter:)` | merge requests in range | 1 call per 100 |