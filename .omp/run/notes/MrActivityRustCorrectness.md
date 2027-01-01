# MrActivityRustCorrectness

Agent output (`agent://MrActivityRustCorrectness`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-31T21-12-25-171Z_01a2cdf2-6753-73bc-b30e-c504e70edacf/MrActivityRustCorrectness.md), collected 2026-12-31T23:06:09.222Z.

{
  "verdict": "pass",
  "checked": [
    "Rules 3.2/4–5 traced: role from first non-system note per discussion.id across pages, reply takes starter's place, one Resolved per discussion, labels by person+createdAt, null skipped; commits_of summary li rules",
    "Pages: only unfinished cursors sent, restarted finished connection ignored, cap counts the batch (1,000 notes still OK), first=1 later (tests/activity.rs a_second_notes_page…, a_finished_connection_is_not_read_again)",
    "Tests fail without the feature: is_by, starters map, element_children, ONE_EARLIER_COMMIT, 6/7-digit ids, page cap (calls.len()==10), restarted labels in 109-notes-n-2 (no l-2 file), offer() via opens_each",
    "Shell: activity_reply offers read.pages (no pictures, RK53) before returning rows; open_page notOffered before, opened after, anna's note stays notOffered; exact INFO line holds counts only",
    "Survivors VF7(b) valid: log_read→() and entry_count→None/Some(0)/Some(1) all change the exact line in yamt-app the_log_line_on_paths_glab. target/mutants since overwritten by another run; not re-read",
    "Deviations accepted: batch() one-line wrapper, PersonEntries for unreadable count, log test in src-tauri (no tracing capture in crate), place_of copy (brief allows); mr-activity list page matches mr-review-mode shape"
  ],
  "findings": [
    {
      "file": "crates/merge-requests/src/activity.rs",
      "line": 230,
      "severity": "should",
      "rule_id": "RK75",
      "problem": "No test sends a batch failure through `repository.refusal`: if `batch_failed` became a plain `Failed { message }`, a login lost mid-session would show glab's raw 401 words, the remembered project would not be forgotten, and every test would still pass (discussions has the same gap). Each new caller copied from this pattern stays untested.",
      "fix": "Add a fake-glab test whose `graphql-activity-<iid>` answers GitLab's UNAUTHORIZED words, then `auth status` logged out: assert each row is `NotLoggedIn` and that `auth status` runs again."
    },
    {
      "file": "tests/glab/README.md",
      "line": 45,
      "severity": "nit",
      "problem": "The `graphql-discussions-<iids>.json` row still says any graphql call with a field `iids` answers it, but an activity query with `iids` now goes to `graphql-activity-…`; nothing breaks, but someone writing a scenario gets the routing wrong.",
      "fix": "Add “and not the activity query” to the discussions row's condition, as the page row says “not the links lookup”."
    }
  ]
}
