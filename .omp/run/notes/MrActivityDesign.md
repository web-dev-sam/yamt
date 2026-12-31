# MrActivityDesign

Agent output (`agent://MrActivityDesign`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-31T21-12-25-171Z_01a2cdf2-6753-73bc-b30e-c504e70edacf/MrActivityDesign.md), collected 2026-12-31T21:47:54.571Z.

{
  "options": [
    {
      "name": "A. Separate per-row notes read, person-filtered in Rust, own window queue",
      "summary": "New read_activity(username, iids) reads each shown row's notes (system notes included) and label events through GraphQL MergeRequestActivity, in batches. Rust keeps the person's entries as an Activity sum type and offers pages before the reply. The window keeps its own cache, one call at a time; ranges are filtered locally; 'opened' comes from the row. The choice is stored under its own key.",
      "visions": [
        2,
        4,
        3,
        1
      ],
      "cost": "~25 Rust files (~1,300 lines with tests), ~20 TS state/ipc files (~900), ~22 window files (~900). One new command, one plan row, one storage key, one colour token in 10 theme blocks. About 80 glab runs for a full 500-row busy list."
    },
    {
      "name": "B. Discussions read and queue carry everything; timeline derived",
      "summary": "RowDiscussions grows system notes, resolved threads, label events and every note's time and author. The timeline is derived from the discussions queue.",
      "visions": [
        5
      ],
      "cost": "Touches every consumer (box, person view, review order). The answer carries two meanings, and RK61/63/72/77 must be re-proved. The query already takes 19.7–23.5 s per 10 busy rows. It is tied to the details setting's lazy/off modes."
    },
    {
      "name": "C. The person's events plus a branch-to-merge-request map",
      "summary": "Read GET /users/:username/events once per person, filter by project, map pushes to rows by sourceBranch.",
      "visions": [
        5
      ],
      "cost": "Smallest Rust (~8 files), but it fails rule 4 (measured): no resolve, ready/draft, edits, reviewers, assignees or labels; thread replies missing; a fork's pushes land in another project; one commit title per push."
    }
  ],
  "recommendation": "A. Only per-row notes plus label events give rule 4's kinds with the person as the doer (measured on gitlab.com, including pushes to someone else's merge request, thread replies and forks), and they match rule 5's per-shown-row reads. The discussions read keeps one meaning. Costs: one command, plan row #212, a storage key, a colour token, and a commit-body parser tied to GitLab's own note texts. The batch time on busy rows is unmeasured; the Rust slice's step 1 measures it logged in and sets ACTIVITY_BATCH.",
  "design_doc": "docs/slices/briefs/mr-activity-design.md",
  "briefs_written": [
    "docs/slices/briefs/mr-activity-rust.md",
    "docs/slices/briefs/mr-activity-state.md",
    "docs/slices/briefs/mr-activity-window.md",
    "docs/slices/briefs/mr-activity-verify.md"
  ],
  "slice_graph": "Sequential, one implementer at a time:\n1. rust (Rust read, shell command, fake glab and its mr-activity scenario).\n2. The orchestrator runs `just bindings`.\n3. state (ipc domain and sources, fixture, core activity.ts, ui/mergeRequestActivity.ts). It needs the generated RowActivity, so it cannot run beside rust (PM4).\n4. window (components, row and page wiring, words, --color-activity and the contrast rule, screenshots). It imports state's API.\n5. Docs keeper, then verify (read-only).",
  "open_questions": [
    "Rule 4 lists 'reopened a thread', but GitLab records no unresolve. The timeline can't show it, and a resolve undone later vanishes from the timeline. Is a timeline without reopen entries acceptable?",
    "Beside approved and revoked, the timeline also shows 'Requested changes' (GitLab's other review verdict, measured). And '1 month' means the last 30 × 24 hours, not a calendar month. Keep both?",
    "On a project as busy as gitlab-org, dots for a full 500-row list take ~80 glab runs, several minutes, filling top to bottom; a filtered list of 30 rows takes 3. Is that wait acceptable, or should activity read only rows currently on screen?"
  ]
}
