# MrActivityRustR1Boundary

Agent output (`agent://MrActivityRustR1Boundary`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-31T21-12-25-171Z_01a2cdf2-6753-73bc-b30e-c504e70edacf/MrActivityRustR1Boundary.md), collected 2026-12-31T23:16:53.732Z.

{
  "verdict": "pass",
  "checked": [
    "#2705 fixed: activity uses discussions' PositionNode (same fields) and calls turn.rs place_of, now pub(crate) and re-exported (discussions.rs:22) at entries.rs:96. The activity copies are deleted.",
    "#2706 fixed: not_sent is only in page.rs, with the same words. Activity read_page delegates to next_cursor(page_info, NO_CURSOR). note_page(project, iid, url) has one body, used by turn.rs:71, read.rs:208 and entries.rs:87.",
    "Discussions behaviour unchanged: place_of's body is identical, note_page's logic is the same with arguments reordered, later_page still checks the cap before the cursor, and page.rs list NO_CURSOR is kept (page/tests.rs:311).",
    "#2707 fixed: read_activity is now in src-tauri merge_requests/activity.rs, shaped like links.rs. commands.rs:93 registers it and the IPC name is unchanged (tests/activity.rs:28).",
    "#2708 fixed: activity/tests.rs:391 asserts ACTIVITY_PAGES * DISCUSSIONS_PER_PAGE == 1_000. DISCUSSIONS_PER_PAGE is the activity query's notes and labels page size (query.rs:188,191).",
    "#2711/#2712 accepted: a new fake-glab test covers a 401 leading to NotLoggedIn rows, and the README discussions row excludes the activity query. Open risks accepted. No new cross-crate edge (PM1)."
  ],
  "findings": []
}
