# MrActivityRust

Agent output (`agent://MrActivityRust`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-31T21-12-25-171Z_01a2cdf2-6753-73bc-b30e-c504e70edacf/MrActivityRust.md), collected 2026-12-31T23:01:35.937Z.

{
  "summary": "A new IPC command `read_activity(username, iids)` reads one person's activity on up to 10 merge requests through glab. It returns `RowActivity` rows covering commits, comments (started or replied), resolves, approve/unapprove/requested changes, ready/draft, title/description edits, reviewers, assignees and labels. Later pages are read per merge request; pages are offered before the reply. `discussions.rs` now shares `first_distinct`. The fake glab routes `MergeRequestActivity`, and a new `mr-activity/` scenario exists. Measured logged in: 7.7–9.0 s, so `ACTIVITY_BATCH` is 10.",
  "files_changed": [
    "crates/merge-requests/src/activity.rs",
    "crates/merge-requests/src/activity/answer.rs",
    "crates/merge-requests/src/activity/commits.rs",
    "crates/merge-requests/src/activity/kinds.rs",
    "crates/merge-requests/src/activity/entries.rs",
    "crates/merge-requests/src/activity/pages.rs",
    "crates/merge-requests/src/activity/tests.rs",
    "crates/merge-requests/src/query.rs",
    "crates/merge-requests/src/query/tests.rs",
    "crates/merge-requests/src/discussions.rs",
    "crates/merge-requests/src/lib.rs",
    "crates/merge-requests/tests/activity.rs",
    "crates/merge-requests/AGENTS.md",
    "scripts/fake-glab/glab",
    "tests/glab/README.md",
    "tests/glab/mr-activity/project.json",
    "tests/glab/mr-activity/graphql-page-1.json",
    "tests/glab/mr-activity/graphql-activity-110-109-108-107-106-105-104.json",
    "tests/glab/mr-activity/graphql-activity-109-notes-n-2.json",
    "tests/glab/mr-activity/graphql-activity-104.err",
    "tests/glab/mr-activity/graphql-activity-104.exit",
    "src-tauri/src/merge_requests.rs",
    "src-tauri/src/merge_requests/activity.rs",
    "src-tauri/src/merge_requests/tests.rs",
    "src-tauri/src/merge_requests/tests/activity.rs",
    "src-tauri/src/commands.rs"
  ],
  "tests_added": [
    {
      "name": "activity::tests::only_the_persons_notes_and_events_are_kept",
      "proves": "RK84: other people's, deleted users' and case-different usernames' notes, approvals, resolves and label events never become the asked person's entries"
    },
    {
      "name": "activity::commits::tests::summary_lines_are_not_commits_and_titles_are_unescaped",
      "proves": "RK84: measured bodies parse; range ids, the 'from branch <code>' li, GitLab's single '1 earlier commit' li and ids that are not hex or under 7 digits are not commits; 7-digit ids are kept; &amp; and &lt;b&gt; are unescaped"
    },
    {
      "name": "activity::commits::tests::an_unreadable_commit_line_drops_the_note",
      "proves": "a first line other than 'added <N> commit(s)' gives None"
    },
    {
      "name": "activity::kinds::tests::ready_draft_and_title_edits_are_told_apart_by_their_text",
      "proves": "an exact READY_NOTE is ready, a body starting '…**draft**' (also 'from <commit>') is draft, anything else is an edited title"
    },
    {
      "name": "activity::kinds::tests::resolved_all_threads_is_dropped",
      "proves": "RK84: discussion, outdated, cross_reference, duo_*, reviewed and a missing action are all dropped"
    },
    {
      "name": "activity::tests::label_events_group_by_user_and_second",
      "proves": "RK84: label events group by identical createdAt in GitLab's order; another user's event at the same second and null labels are left out"
    },
    {
      "name": "activity::tests::a_reply_in_anothers_thread_is_replied",
      "proves": "RK84: role comes from the first non-system note per discussion.id, and a reply takes its discussion's first place"
    },
    {
      "name": "activity::tests::a_thread_resolved_by_the_person_is_one_resolved_entry_with_its_first_notes_place",
      "proves": "one Resolved per discussion at resolvedAt, with the first note's place and page; pages are kept once"
    },
    {
      "name": "activity::tests::a_finished_connection_is_not_read_again",
      "proves": "RK84: a later page sends only the unfinished cursor, and a restarted finished connection is ignored"
    },
    {
      "name": "activity::tests::unfinished_label_events_alone_ask_with_their_cursor_alone",
      "proves": "labelsAfter is sent alone, and re-sent notes are ignored"
    },
    {
      "name": "activity::tests::more_than_ten_pages_fails_that_row_alone",
      "proves": "ACTIVITY_PAGES caps the queries per row; only that row fails"
    },
    {
      "name": "activity::tests::a_later_page_failing_or_without_a_cursor_fails_that_row_alone",
      "proves": "a failing later page, a missing endCursor and an absent iid each fail only their own row"
    },
    {
      "name": "activity::tests::the_batch_is_the_first_distinct_iids",
      "proves": "the batch is the first 10 distinct iids; first_distinct cuts at its count"
    },
    {
      "name": "activity::tests::unreadable_commit_notes_are_counted_not_shown_and_the_batch_score_kept",
      "proves": "only the person's commit notes that cannot be read count as unreadable; the batch keeps GitLab's score"
    },
    {
      "name": "query::tests::the_activity_query_is_one_line_as_designed_and_its_argv_is_exact",
      "proves": "the query text matches the design, and the cursor fields are added only when given"
    },
    {
      "name": "tests/activity.rs (7 tests on mr-activity/)",
      "proves": "sam on !110–!104: rows as designed, every kind, pages in order; !109 page 2 read alone, label events once; !107 failed; !104 alone fails with glab's words; anna and ben get only their own"
    },
    {
      "name": "src-tauri merge_requests::tests::activity (3 tests)",
      "proves": "the command answers through IPC; a comment's page is notOffered before and opened after; no project fails each row; the log line holds counts only"
    }
  ],
  "smoke_evidence": [
    {
      "command": "step 1: glab api graphql -f query=<design §3.1 query> -f fullPath=gitlab-org/gitlab -F iids=[278431,286320,277182,285888,257253,280336,284933,286724,281602,273279] -F first=10 (glab 1.141.0, logged in as samubr, 2026-12-31 21:50 UTC, 3 runs)",
      "observed": "run 1 exit 0, 7666 ms, 748801 bytes; run 2 8224 ms; run 3 8971 ms. queryComplexity {score:109, limit:250}. 6 of 10 hasNextPage, at most 27 label events each, errors null. Under 10 s, so ACTIVITY_BATCH = 10."
    },
    {
      "command": "cargo test -p yamt-merge-requests",
      "observed": "all green: lib 259 passed (17 activity/query); tests/activity.rs 7 passed; every other integration file ok, 0 failed"
    },
    {
      "command": "cargo test -p yamt-app --lib merge_requests::tests",
      "observed": "test result: ok. 58 passed; 0 failed; 46 ignored. Includes read_activity_answers_through_the_command, a_read_logs_its_counts_and_score_but_no_name_body_or_address, no_gitlab_project_fails_each_asked_row"
    },
    {
      "command": "cargo clippy --workspace --all-targets --features yamt-app/bindings -- -D warnings",
      "observed": "no warnings or errors"
    },
    {
      "command": "cargo fmt --all --check",
      "observed": "FMT-OK"
    },
    {
      "command": "just mutants HEAD",
      "observed": "113 mutants tested in 14m: 4 missed, 82 caught, 26 unviable, 1 timeout"
    }
  ],
  "mutation": {
    "command": "just mutants HEAD → 113 mutants: 82 caught, 26 unviable, 1 timeout (pages.rs:41 += → *= loops forever, so the 10-page test catches it by timeout), 4 missed",
    "survivors": [
      "activity.rs:310 log_read → () — gate-covered: yamt-app the_log_line_on_paths_glab asserts the exact info line; the crate cannot capture tracing",
      "activity.rs:330 entry_count → None — gate-covered: the same yamt-app log test (answered=6 failed=1 entries=19)",
      "activity.rs:330 entry_count → Some(0) — gate-covered: the same yamt-app log test",
      "activity.rs:330 entry_count → Some(1) — gate-covered: the same yamt-app log test"
    ]
  },
  "acceptance_not_run": [],
  "deviations_from_brief": [
    "discussions.rs: discussions/tests.rs (not owned) calls `batch(iids)`, so `batch` stays as a 1-line private fn calling the new `pub(crate) first_distinct(iids, count)`. Both callers behave as before; activity uses first_distinct.",
    "person_entries returns `PersonEntries { entries, pages, unreadable }`, not the brief's `(Vec<ActivityEntry>, Vec<WebPage>)`, so rule 6's log can count unreadable commit notes. The log field is named `unreadable`.",
    "place_of, note_page and the 'GitLab sent no merge request !N' text are copied into activity/: turn.rs and discussions/pages.rs are not owned, and their forms take discussions' own NoteNode/PositionNode types. A cross-module share would need pub(crate) there plus a common position type.",
    "commits.rs also treats an li with element children, or GitLab's single '1 earlier commit' li, as a summary. commit_service.rb (master, read 2026-12-31) writes one full id there, which the brief's hex rule alone would count as a commit.",
    "The 'log holds no name, body or address' acceptance item is proven in src-tauri tests/activity.rs (exact info line), not in crates/merge-requests/tests/activity.rs: the crate has no tracing-subscriber dev-dep and Cargo.toml is not owned.",
    "Scenario: the batch file covers all 7 shown rows, as the app asks them in one call. !107 is absent; !104 is in it with anna's note only. graphql-activity-104.err/.exit fail when !104 is asked alone.",
    "activity_query reuses discussions::DISCUSSIONS_PER_PAGE (GitLab's default 100 page size) for `first: 100`. query.rs now shares a merge_requests_args helper between discussions_args and activity_args.",
    "Left for the docs keeper (not owned): architecture §3.5/§3.9/§4, ipc-contract, project-map tree.md (new activity files), src-tauri/AGENTS.md (the read_activity command), risk-register RK84, plan #212. `just map-check` and `just bindings-check` fail until those updates and `just bindings` are done."
  ],
  "open_risks": [
    {
      "location": "src-tauri/src/merge_requests.rs",
      "risk": "The file is now 454 lines, past RS6's 400 (it was 434). A split is outside this slice."
    },
    {
      "location": "crates/merge-requests/src/activity/answer.rs:29",
      "risk": "resourceLabelEvents is Option: null means no events. An older GitLab without the field fails the whole batch with GitLab's error, as the design accepts."
    },
    {
      "location": "crates/merge-requests/src/activity/entries.rs:88",
      "risk": "Role and place come from the first non-system note seen in this read. If GitLab drops a hidden note (a measured page had 98 nodes with hasNextPage true), a reply may be shown as Started."
    },
    {
      "location": "crates/merge-requests/src/activity/tests.rs, crates/merge-requests/tests/activity.rs",
      "risk": "Both test files are over 400 lines (493 and 433), as discussions/tests.rs already is."
    }
  ]
}
