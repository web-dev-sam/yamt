# MrConflictCountsDesign

Agent output (`agent://MrConflictCountsDesign`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-07T11-28-34-760Z_01a25043-41c8-70d7-9791-3f127c29f649/MrConflictCountsDesign.md), collected 2026-12-07T12:05:21.057Z.

{
  "options": [
    {
      "name": "A — the check counts conflicts as it merges; counts in Readiness::Conflicts",
      "summary": "merge-tree -z --no-messages returns the conflicted stages; on the check's worker the stages are read without fetching, decoded by merge-core's text rule (moved from session), then compute_chunks + new merge-core line_counts. Conflicts { also, count: counted{lines,paths≤5,morePaths,notText} | notCounted{why} }. MergedPairs keeps the counts. GitLab-only conflicts are sent with one of nine reasons.",
      "visions": [
        2,
        4,
        5,
        1
      ],
      "cost": "≈1,950 changed lines in 3 slices; Readiness.conflicts gains count, 2 IPC types plus LineCounts; MergeOutcome carries stages; merge-requests depends on merge-core, dev-deps on session and local-merge"
    },
    {
      "name": "B — count on first hover through a new command",
      "summary": "Same counting code, but the check only remembers each row's pair; a new count_conflicts(iid) command and Source method (3 implementations) count when the icon is first hovered; the window holds per-row count state with a generation; tooltip shows 'Counting…' then the words.",
      "visions": [
        5
      ],
      "cost": "≈A + 500 lines, one command, a second state and writer per row (vision 2), a refresh race, a second cache by pair; the reasons still need A's sweep"
    },
    {
      "name": "C — yamt-session counts through a closure from the shell",
      "summary": "session gains count_stages(root, stages) reusing its own stored/content/compute_chunks; check_conflicts takes a counting closure built by src-tauri.",
      "visions": [
        2
      ],
      "cost": "≈A + 200 lines; PM1 forbids the shell naming gitio types (re-export or wrapper), a closure threaded into worker threads, the deadline in another crate; A's end-to-end test already proves A equals session's rule"
    }
  ],
  "recommendation": "Option A. The count is a by-product of the merge the check already runs. It is stored with that merge's outcome and carried by the row's one readiness, and the existing 'send when it differs from GitLab's' rule sends it. One counting rule sits in merge-core beside compute_chunks, and the text rule moves there. RK80's test runs Resolve (local_merge::start) and MergeSession to prove the numbers equal what the window shows. Eleven decisions are listed in design §4; proposed plan row #208.",
  "design_doc": "docs/slices/briefs/mr-conflict-counts-design.md",
  "briefs_written": [
    "docs/slices/briefs/mr-conflict-counts-core.md",
    "docs/slices/briefs/mr-conflict-counts-check.md",
    "docs/slices/briefs/mr-conflict-counts-web.md",
    "docs/slices/briefs/mr-conflict-counts-verify.md"
  ],
  "slice_graph": "Sequential. 1 core (rust-impl: merge-core text.rs/count.rs, session decode.rs) → 2 check (rust-impl: gitio merge_tree stages and local blob reads, merge-requests count/reasons/scenario, src-tauri tests; needs 1) → orchestrator commits Cargo.lock and runs just bindings → 3 web (web-impl; needs 2, the bindings and the parts A/B commit; wires the window; the docs keeper runs beside it) → 4 verify (needs 3 and the docs keeper: tree.md must name text.rs and count.rs for map-check).",
  "open_questions": []
}
