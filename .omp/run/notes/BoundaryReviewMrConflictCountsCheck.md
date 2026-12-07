# BoundaryReviewMrConflictCountsCheck

Agent output (`agent://BoundaryReviewMrConflictCountsCheck`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-07T11-28-34-760Z_01a25043-41c8-70d7-9791-3f127c29f649/BoundaryReviewMrConflictCountsCheck.md), collected 2026-12-07T13:05:39.401Z.

{
  "verdict": "pass",
  "checked": [
    "Ownership: every touched source is in the brief's Owned globs (check/merges.rs, conflict_count{,/tests}.rs under merge-requests/src/**). Cargo.lock, bindings.ts and .omp/run are the orchestrator's, as the brief says.",
    "PM1: merge-requests' normal yamt-* deps are gitio, range and merge-core; session and local-merge are dev-only (RK80). src-tauri names no yamt_gitio or yamt_merge_core; its tests use JSON literals.",
    "Contract matches the brief: MergeOutcome (Clone/Debug/Eq, Conflicts{stages}), local_blob_sizes and local_blob_reader, is_regular_file, Readiness.count, ConflictCount, NotCountedReason, and the crate-private signatures.",
    "Deviations accepted: Merged in readiness.rs (no readiness→check edge), merges.rs split for RS6 (check.rs is 398 lines), version() failure→gitFailed, !11 sent as commitsUnknown, finished_within plus pub(crate) failure.",
    "Open risk accepted: may_be_text restates session open.rs's file rule, as design option A accepts. RK80's test is the detector, and local = stage 3 = source matches Resolve's orientation.",
    "State: MergedPairs is still written only inside check. state.md row 71 (MergeOutcome→Merged) is the docs keeper's. The frontend's conflicts literals lack count until MrConflictCountsWeb, as planned."
  ],
  "findings": [
    {
      "file": "crates/merge-requests/src/row.rs",
      "line": 140,
      "severity": "should",
      "rule_id": "CP2",
      "problem": "Two docs on CheckedRow are now false and are emitted into bindings.ts for the web slice: the type doc ('A row's readiness once yamt merged GitLab's two commits itself') and the readiness field doc at line 146 ('Its readiness after the local merge'). The sweep now sends rows that no local merge decided. As it grows, the window's reader will trust a contract the producer no longer keeps.",
      "fix": "Reword both docs to say what crates/merge-requests/AGENTS.md says: 'a row the local check changed, or a GitLab conflict it could not count, with why'."
    },
    {
      "file": "crates/merge-requests/src/conflict_count.rs",
      "line": 175,
      "severity": "should",
      "rule_id": "copied-decision",
      "problem": "`add` repeats the three per-field saturating adds that merge-core's count.rs `line_counts` (lines 28-30) already does. A field added to LineCounts would compile and be silently left out of the per-row sum.",
      "fix": "Give merge-core one `LineCounts::saturating_add(self, other) -> LineCounts` used by both line_counts and conflict_count; that is a follow-up, because merge-core was read-only here."
    },
    {
      "file": "crates/gitio/src/repo.rs",
      "line": 159,
      "severity": "nit",
      "problem": "The same fetch/no-fetch choice is written two ways. blob.rs shares a private `sizes(oids, LazyFetch)` for its pair, while local_blob_reader copies blob_reader's `[CAT_FILE, \"--batch\"]` command. Nothing gets harder now.",
      "fix": "Have blob_reader and local_blob_reader both call a private `reader(LazyFetch)`, as blob.rs `sizes` does."
    }
  ]
}
