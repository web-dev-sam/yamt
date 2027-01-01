# MrActivityRustR1Correctness

Agent output (`agent://MrActivityRustR1Correctness`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-31T21-12-25-171Z_01a2cdf2-6753-73bc-b30e-c504e70edacf/MrActivityRustR1Correctness.md), collected 2026-12-31T23:17:24.456Z.

{
  "verdict": "pass",
  "checked": [
    "2711 fixed: a 401 batch gives 1 query, then 1 auth status (logged out), and each row is NotLoggedIn. A plain-Failed batch_failed would leave the rows Failed with no auth status, so the test would fail (tests/activity.rs new test).",
    "2711 fixture follows README rules 29/50 (.status/.err beside the json). after-post-1 starts only after answered_posts(1). The activity read makes no posts, so other mr-activity tests are unaffected.",
    "2705 fixed, discussions unchanged: the deleted PositionNode had the same fields/serde as discussions/answer.rs:90. place_of body unchanged. note_page now takes (project,iid,url) at all 3 callers, with an equivalent body.",
    "2706: not_sent and next_cursor now each have one copy in page.rs. The list keeps its NO_CURSOR words. Discussions' later_page keeps its cap-before-cursor order (deviation accepted).",
    "2707/2708/2712: read_activity moved to activity.rs, IPC name kept. The 1_000 tie is asserted; DISCUSSIONS_PER_PAGE is the activity first: (query.rs:188). The README discussions row now excludes activity.",
    "Mutants R1: 23 total, 13 caught, 10 unviable, no kept survivors, so there was no VF7 reason to check. I ran no tests."
  ],
  "findings": []
}
