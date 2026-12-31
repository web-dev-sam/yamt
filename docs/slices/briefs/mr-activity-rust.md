# Slice mr-activity-rust — one person's activity on the listed merge requests, read through glab

Feature "merge-request activity", build 1 of 3. After it, the orchestrator runs `just bindings`, then
`mr-activity-state`. Request: `docs/slices/request-mr-activity.md` (read it whole); rules 4 and 6 are this slice's.
Design: `docs/slices/briefs/mr-activity-design.md` §1, §3, §7 (read those sections). Proposed plan row #212. Vision:
one source of truth: the person's entries ride one answer per shown row, never a second read of the discussions.

Facts (given; measured logged out on gitlab.com, 2026-12-31, design §0–§1):

- **The source** is `MergeRequest.notes` (`system`, `systemNoteMetadata { action }`, `author { username }`, `body`,
  `createdAt`, `url`, `position`, `discussion { id resolvedAt resolvedBy { username } }`), oldest first, plus
  `MergeRequest.resourceLabelEvents { action ADD|REMOVE, createdAt, user { username }, label { title } }`.
- **The full query of design §3.1** scored 137 of 200 logged out on the 10 busiest open merge requests of
  gitlab-org/gitlab: 6 of them had a second notes page, and none had more than 100 label events.
- **Measured action values and bodies.** The commit bodies are copied verbatim:
  - `commit`: `added 1 commit\n\n<ul><li>d8c9751ce12f91e6f594feae2cac720976f12049 - Apply 1 suggestion(s) to 1 file(s)</li></ul>\n\n[Compare with previous version](/gitlab-org/gitlab/-/merge_requests/287739/diffs?diff_id=2312932420&start_sha=1464fc2f4c701f4a2b01f24bd180819413ba7f2e)`
  - `commit` with two: `added 2 commits\n\n<ul><li>63bdd1769427e58e683a943f9dedf7fef63a2c3a - fix: return only matching group-site deployments for scoped lookups</li><li>d4b50ab5ba765e262ba20513e1a9009529afb5d6 - fix: list only Pages-bearing children in child_names</li></ul>\n\n[Compare with previous version](…)`
  - `approved`: `approved this merge request`
  - `requested_changes`: `requested changes`
  - `title`: `marked this merge request as **ready**`
  - `title`: `<p>changed title from <code class="idiff"><span class="idiff left deletion">Draft: </span>Scope Pages namespace lookups to the request path<span class="idiff right deletion"> [ci skip]</span></code> to <code class="idiff">Scope Pages namespace lookups to the request path</code></p>`
  - `description`: `changed the description`
  - `reviewer`: `requested review from @GitLabDuo and @duo-security-review-gitlab-org`
  - `assignee`: `assigned to @rfarber`
  - `discussion`: `resolved all threads`, at the same second as that thread's `resolvedAt`
  - also `outdated`, `cross_reference`, `duo_agent_started` and `duo_agent_completed`
- **Texts from GitLab's source** (`app/services/system_notes/merge_requests_service.rb`, master):
  - `unapproved this merge request` (action `unapproved`)
  - `marked this merge request as **draft**` (action `title`; also `… **draft** from <commit ref>`)
- **The commit body** (`app/services/system_notes/commit_service.rb`, master):
  - The first line is `added N commit` or `added N commits`.
  - Each new commit is a `<li><full sha> - <title></li>` with the title HTML-escaped; older GitLab wrote a short id
    [INFERENCE].
  - Past 10 commits, the oldest fold into `<li><sha>...<sha> - N earlier commits</li>` (or `..`).
  - Existing commits show as `<li><sha>...<sha> - N commits from branch <code>main</code></li>`.
- **No unresolve record.** `Discussions::UnresolveService` creates no note.
- **A commit note's author is the pusher.** `kevenhughes`'s note on `rfarber`'s !287739 matches his push event.
- **Glab and code to reuse:**
  - The deadline: `crates/gitio/src/glab.rs:14` `GLAB_TIMEOUT` 20 s.
  - The model read: `crates/merge-requests/src/discussions.rs` (`read_discussions`, `batch` at ~210, `unanswered`,
    `through_glab`, `answered`, `log_read`, `repository.refusal(glab, message)` for RK75), and
    `discussions/turn.rs` `place_of` and `note_page`.
  - `WebPage::note(origin, web_path, iid, url)` (`web_page.rs`).
  - The query args model: `query.rs:150-190` (`discussions_query`, `discussions_args`).
- **The shell:** `src-tauri/src/merge_requests.rs:326-340` `read_discussions` (a `blocking_reply` worker) and
  `merge_requests/discussions.rs` `discussions_reply` (no project → `unread_discussions(iids, NO_PROJECT)`; else read,
  `offer(state, pages, pictures)`, return rows). The command is registered in `src-tauri/src/commands.rs:92`. Shell
  tests are in `src-tauri/src/merge_requests/tests/discussions.rs` (the path-glab re-run pattern).
- **The fake glab:** `scripts/fake-glab/glab` `graphql()` (`:170-221`); the links lookup's `case` arm (`:177-182`)
  is the model for a route by query name ahead of the `iids` route. Scenario docs: `tests/glab/README.md` (table
  rows for each `graphql-*` file, and one bullet per scenario).

## Target

**Owned:**

- Rust crate: `crates/merge-requests/src/activity.rs` (new), `crates/merge-requests/src/activity/**` (new),
  `crates/merge-requests/src/query.rs`, `crates/merge-requests/src/query/tests.rs`,
  `crates/merge-requests/src/discussions.rs` (only `batch` → `pub(crate) fn first_distinct(iids, count)`, its
  callers unchanged in behaviour), `crates/merge-requests/src/lib.rs`, `crates/merge-requests/tests/activity.rs`
  (new), `crates/merge-requests/AGENTS.md`.
- Fake glab: `scripts/fake-glab/glab`, `tests/glab/README.md`, `tests/glab/mr-activity/**` (new).
- Shell: `src-tauri/src/merge_requests.rs`, `src-tauri/src/merge_requests/activity.rs` (new),
  `src-tauri/src/merge_requests/tests.rs`, `src-tauri/src/merge_requests/tests/activity.rs` (new),
  `src-tauri/src/commands.rs`.

**Read-only:** everything else. `frontend/src/ipc/bindings.ts` is generated: the orchestrator runs `just bindings`
after your patch; do not run it into the patch.

**Non-goals:** the window, any TS; reopened threads (GitLab records none); merged or closed merge requests; any write.

## Contract (fixed; you may add, never change)

```rust
// crates/merge-requests/src/activity.rs — pub use from lib.rs: ACTIVITY_BATCH, RowActivity, ActivityAnswer,
// ActivityEntry, Activity, CommentRole, ReadActivity, read_activity, unread_activity
pub const ACTIVITY_BATCH: usize;   // step 1 decides 10, 5 or 3; its doc comment holds the measurement
pub(crate) const ACTIVITY_PAGES: u32 = 10;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Type)] #[serde(rename_all = "camelCase")]
pub struct RowActivity { pub iid: MergeRequestIid, pub answer: ActivityAnswer }

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Type)] #[serde(tag = "kind", rename_all = "camelCase")]
pub enum ActivityAnswer {
    Read { entries: Vec<ActivityEntry> },
    GlabMissing,
    NotLoggedIn { detail: String },
    Failed { message: String },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Type)] #[serde(rename_all = "camelCase")]
pub struct ActivityEntry { pub at: String, pub what: Activity }

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Type)] #[serde(tag = "kind", rename_all = "camelCase")]
pub enum Activity {
    Commits { count: u32, titles: Vec<String> },
    Comment { role: CommentRole, place: DiscussionPlace, text: String, page: Option<WebPage> },
    Resolved { place: DiscussionPlace, page: Option<WebPage> },
    Approved,
    Unapproved,
    RequestedChanges,
    MarkedReady,
    MarkedDraft,
    EditedTitle,
    EditedDescription,
    Reviewers { text: String },
    Assignees { text: String },
    Labels { added: Vec<String>, removed: Vec<String> },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Type)] #[serde(rename_all = "camelCase")]
pub enum CommentRole { Started, Replied }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadActivity { pub rows: Vec<RowActivity>, pub pages: Vec<WebPage> }

#[must_use] pub fn read_activity(repository: &GitLabRepository, glab: Option<&Glab>, username: &str,
                                 iids: &[MergeRequestIid]) -> ReadActivity;
#[must_use] pub fn unread_activity(iids: &[MergeRequestIid], message: &str) -> Vec<RowActivity>;
```

The shell command:

```rust
#[tauri::command] #[specta::specta]
pub(crate) async fn read_activity<R: Runtime>(window: WebviewWindow<R>, username: String,
    iids: Vec<MergeRequestIid>) -> Result<Vec<RowActivity>, IpcError>
```

- It runs on a `blocking_reply` worker and calls `activity::activity_reply(&window.state(), Glab::find().as_ref(),
  &username, &iids)`.
- `activity_reply`: no project → `unread_activity(iids, NO_PROJECT)`; else `read_activity`, then `offer(state,
  read.pages, Vec::new())`, then `read.rows`. Pages are offered before the return.
- Registered in `commands.rs` beside `read_discussions`.

The fake-glab route is a `case` arm in `graphql()` before the `iids` route. A field `query` starting
`query MergeRequestActivity` answers `graphql-activity-<iids>`, where `<iids>` is the `iids` field without quotes,
brackets or spaces, commas as `-`. Then `-notes-<v>` is appended when a field `notesAfter=<v>` is given, then
`-labels-<v>` when a field `labelsAfter=<v>` is given.

## Change

1. **Measure** (read-only GETs with the owner's logged-in glab; never a write).
   - Run the design §3.1 query (`glab api graphql -f query=… -f fullPath=gitlab-org/gitlab -F iids='[…10 iids…]' -F
     first=10`) with `time`, on the design's 10 iids (§1.3: 278431, 286320, 277182, 285888, 257253, 280336, 284933,
     286724, 281602, 273279), or the 10 open merge requests with the most notes of the 100 last updated today.
   - Record the score, the bytes and the seconds.
   - `ACTIVITY_BATCH` = 10 if that run takes under 10 s (half of `GLAB_TIMEOUT`). Else time 5 of them, and so on down
     to 3.
   - Write the numbers and the date into `ACTIVITY_BATCH`'s doc comment, as `DISCUSSION_BATCH`'s holds its own.
   - If glab cannot run logged in, say so in `acceptance_not_run`, keep 10, and keep the comment's words to the design's
     logged-out score.
2. **The query.** `query.rs`: `activity_query()` (one line, the design §3.1 query verbatim) and
   `activity_args(full_path, iids, notes_after: Option<&str>, labels_after: Option<&str>)` (`-f query`, `-f
   fullPath`, `-F iids=<JSON array of strings>`, `-F first=<count>`, then `-f notesAfter=` / `-f labelsAfter=` only
   when given). Add a test in `query/tests.rs`.
3. **The answer's types.** `activity/answer.rs`: serde structs for the answer, and `parsed(json) -> Result<Batch,
   String>`, where `Err` is GitLab's first `errors` message (as `discussions/answer.rs` `parsed_batch`).
4. **System notes.** `activity/kinds.rs`: `system_activity(action: Option<&str>, body: &str) -> Option<Activity>`,
   the table of design §3.2 rule 4 (an exhaustive `match` on the action string, with `_ => None` for the dropped
   ones). `activity/commits.rs`: `commits_of(body) -> Option<Activity>`, rule 5. Use `dom_query` for the `li` texts
   (already a dependency); the id part is 7–40 hex digits, and anything else is a summary line.
5. **The person's entries.** `activity/entries.rs`: `person_entries(username, iid, project, notes, label_events) ->
   (Vec<ActivityEntry>, Vec<WebPage>)`, design §3.2 rule 4:
   - comment role by first-seen `discussion.id`;
   - place from the discussion's first non-system note (reuse `turn.rs` `place_of`: make it `pub(crate)` only if you
     must, and say so in `deviations_from_brief`, since `turn.rs` is not owned; else build the same match on
     `PositionNode`'s fields);
   - one `Resolved` per discussion whose `resolvedBy.username` is the person;
   - label events grouped by identical `createdAt`.
6. **Later pages.** `activity/pages.rs`: the batch plus later pages per design §3.2 rules 1–3:
   - `ACTIVITY_PAGES` per merge request;
   - a finished connection's re-sent nodes ignored;
   - failures per row as in `discussions.rs`;
   - `first_distinct` shared (rename `discussions.rs` `batch`, both callers use it).
7. **The read.** `activity.rs`: `read_activity`, `unread_activity`, the log line (counts only, rule 6), and
   `From<ProjectRefusal> for ActivityAnswer`.
8. **The shell.** `merge_requests/activity.rs` `activity_reply`, the command in `merge_requests.rs`, its
   registration, and a shell test in `merge_requests/tests/activity.rs` (the `discussions.rs` test pattern).
9. **The fake glab.** The route; scenario `tests/glab/mr-activity/` per design §3.4. Its list page !110–!104 is
   `mr-review-mode/`'s shape: the list query's fields, no `diffHeadSha`, no pipeline. Add a README table row for
   `graphql-activity-…` and a scenario bullet saying what each file holds, as the others do.

## Acceptance

- Rust unit tests (names may differ; each proves the risk named):
  - `only_the_persons_notes_and_events_are_kept` (RK84)
  - `summary_lines_are_not_commits_and_titles_are_unescaped` (the measured bodies + an "earlier commits" `li` + a
    "from branch" `li` + a 7-digit id + `&amp;` in a title; RK84)
  - `an_unreadable_commit_line_drops_the_note`
  - `ready_draft_and_title_edits_are_told_apart_by_their_text`
  - `resolved_all_threads_is_dropped` (RK84)
  - `label_events_group_by_user_and_second` (null label skipped; RK84)
  - `a_reply_in_anothers_thread_is_replied` (RK84)
  - `a_thread_resolved_by_the_person_is_one_resolved_entry_with_its_first_notes_place`
  - `a_finished_connection_is_not_read_again` (RK84)
  - `more_than_ten_pages_fails_that_row_alone`
  - `the_batch_is_the_first_distinct_iids`
- `crates/merge-requests/tests/activity.rs` against the fake glab (`mr-activity/`):
  - sam's activity on !110–!105 arrives with every `Activity` variant at least once;
  - !109's second page is read, and its label events are read once;
  - !107 is `Failed`; the !104 call failing answers `Failed` with glab's words;
  - anna's and ben's reads keep only theirs;
  - the log line holds no name, body or address.
- The shell test: `read_activity` answers through the command, and a `Comment`'s page then answers `open_page` with
  `opened` (offered), not `notOffered`.
- `cargo test -p yamt-merge-requests`, `cargo test -p yamt-app` (the new test), `cargo clippy --all-targets`, `cargo
  fmt --check` clean; `just mutants HEAD` for the patch.
- `smoke_evidence` holds step 1's measurement: the command, its seconds, its score and the chosen `ACTIVITY_BATCH`.

## Skills

`skill://rust-conventions`, `skill://ipc-contract`, `skill://risk-register` (RK53, RK60, RK75 rows; the proposed
RK84 in the design §7), `skill://verification`.
