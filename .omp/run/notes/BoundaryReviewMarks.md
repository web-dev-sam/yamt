# BoundaryReviewMarks

Agent output (`agent://BoundaryReviewMarks`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-02T21-01-30-430Z_01a2388f-fdbe-7633-94b9-2bd42c5fae5e/BoundaryReviewMarks.md), collected 2026-12-03T09:32:28.828Z.

{
  "verdict": "pass",
  "checked": [
    "Ownership: commit touches only Owned files plus .omp/run artifacts; no new import edge; PM1 holds (reviewed depends on range/gitio/merge-core only).",
    "Contract: unreviewed_paths signature and lib.rs re-export match the brief; the CLI brief's call and its error-by-Display need are served (Error is thiserror).",
    "One source per fact: open and unreviewed_paths share review_folder (store.rs:175) and classified; Rust rule is one match with no wildcard (store.rs:167, RS9); isReviewed is the only TS site.",
    "isReviewed (rangeReviewed.ts:53) keeps signature and results and uses the TS3 never-default form; its NoCoverage survivor is unreachable and checked by typecheck (VF7 c), accepted.",
    "State: state.md:66 still has one writer (open/mark/unmark); the new fn only reads and creates nothing. AGENTS.md describes it as read-only, lock-free, list order, with isReviewed as its TS twin.",
    "Deviations accepted: tests/unreviewed/ is a module like stored_file/; the TS test uses test.each. Open risk (blocked thread, bounded by LOCK_WAIT) accepted. RS6 sizes fine."
  ],
  "findings": [
    {
      "file": "crates/reviewed/tests/unreviewed/mod.rs",
      "line": 133,
      "severity": "nit",
      "problem": "`refused(json)` repeats the setup in `stored_file::stored(json)` (stored_file/mod.rs:28) and reuses the name of `fixture::refused(data, range)`, which has a different signature. The next refusal test will have to choose between two `refused` helpers. Nothing else gets harder.",
      "fix": "Move `stored(json)` into `fixture` and build the new helper on it under a name of its own, such as `refused_by_unreviewed_paths(json)`."
    }
  ]
}
