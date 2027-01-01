# MrActivityRustBoundary

Agent output (`agent://MrActivityRustBoundary`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-31T21-12-25-171Z_01a2cdf2-6753-73bc-b30e-c504e70edacf/MrActivityRustBoundary.md), collected 2026-12-31T23:04:41.843Z.

{
  "verdict": "fail",
  "checked": [
    "Ownership: all 26 changed files are in Owned. discussions.rs changes only first_distinct plus the kept 1-line batch wrapper. Accepted the deviation: discussions/tests.rs (not owned) calls batch.",
    "Edges (PM1): activity/ uses only crate modules, gitio Glab and the existing dom_query dep. The shell reaches only yamt_merge_requests' pub API. No new crate dependency; the activity→discussions edge for first_distinct is the brief's.",
    "Contract: lib.rs pub-uses the listed items; types and serde tags as fixed. The command uses blocking_reply and is registered beside read_discussions. activity_reply offers pages through offer, pages' one writer (state.md row 72).",
    "Accepted deviations: PersonEntries adds an unreadable count for the rule-6 log; the log is proven in src-tauri (no tracing-subscriber in the crate); commits.rs summary rules cite commit_service.rb; merge_requests_args is shared in query.rs.",
    "Comments (CP1): kinds.rs and commits.rs constants cite their GitLab source files. ACTIVITY_BATCH's doc holds the measurement, as DISCUSSION_BATCH's does. No narration, TODO or section headers.",
    "Fake glab: the MergeRequestActivity case arm comes before the iids route, as in the contract. README has the graphql-activity table row and an mr-activity bullet saying what each file holds."
  ],
  "findings": [
    {
      "file": "crates/merge-requests/src/activity/entries.rs",
      "line": 203,
      "severity": "block",
      "rule_id": "growth-copied-decision",
      "problem": "place_of and an identical PositionNode (activity/answer.rs:56) copy discussions/turn.rs:93 and discussions/answer.rs:90. DiscussionPlace's rule (no position → Overview, else newLine or oldLine) now has two copies, so changing one makes the activity entry and the discussion box place the same thread differently.",
      "fix": "Re-export discussions::answer::PositionNode and make turn.rs place_of pub(crate) (one keyword each; widen Owned). activity/answer.rs then uses that PositionNode and entries.rs calls the shared place_of."
    },
    {
      "file": "crates/merge-requests/src/activity/pages.rs",
      "line": 18,
      "severity": "should",
      "problem": "not_sent repeats discussions/pages.rs:11 word for word, and tests pin each copy. read_page repeats page.rs next_cursor's match. note_page (entries.rs:214) repeats turn.rs note_page's glue. A wording or cursor-rule change must find every copy, or rows that fail the same way read differently.",
      "fix": "Move not_sent into page.rs beside NO_PROJECT/NO_MERGE_REQUEST for both pages.rs files. Change turn.rs note_page to take `url: Option<&str>` so activity calls it (widen Owned to page.rs, discussions/pages.rs, turn.rs)."
    },
    {
      "file": "src-tauri/src/merge_requests.rs",
      "line": 342,
      "severity": "should",
      "rule_id": "RS6",
      "problem": "Adding read_activity takes the shell hub from 434 to 454 lines, deeper past RS6's 400. links.rs, description.rs and discussion_thread.rs already keep each feature's command beside its reply in the submodule, so each new GitLab feature added this way grows the hub further.",
      "fix": "Move the read_activity command into merge_requests/activity.rs beside activity_reply (as links.rs does), declare it `pub(crate) mod activity`, and register `merge_requests::activity::read_activity` in commands.rs."
    },
    {
      "file": "crates/merge-requests/src/activity/pages.rs",
      "line": 7,
      "severity": "should",
      "rule_id": "RS13",
      "problem": "The hand-written \"1,000\" in TOO_MANY_NOTES is ACTIVITY_PAGES × DISCUSSIONS_PER_PAGE, but nothing ties them, unlike discussions/tests.rs:372 for its own message. Changing either constant leaves the user-facing message stale with no test failing.",
      "fix": "In more_than_ten_pages_fails_that_row_alone, add `assert_eq!(ACTIVITY_PAGES * DISCUSSIONS_PER_PAGE, 1_000)`, as discussions/tests.rs does."
    },
    {
      "file": "crates/merge-requests/src/query.rs",
      "line": 188,
      "severity": "nit",
      "problem": "The activity query's notes and label-event page sizes come from DISCUSSIONS_PER_PAGE, so a reader thinks they depend on the discussions read. Nothing else gets harder.",
      "fix": "Rename DISCUSSIONS_PER_PAGE to GRAPHQL_PAGE_SIZE with the LSP (its doc already describes GitLab's generic default_max_page_size)."
    },
    {
      "file": "crates/merge-requests/src/activity.rs",
      "line": 155,
      "severity": "nit",
      "problem": "Fetch, the answer.rs node types and kinds.rs COMMIT_ACTION/system_activity are pub(crate), but only activity/ uses them. A reader looking for other users across the crate finds none. Nothing else gets harder.",
      "fix": "Narrow them to private (Fetch) or pub(super) (answer.rs types, kinds.rs items)."
    }
  ]
}
