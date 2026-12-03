# UnreviewedFlagMarks

Agent output (`agent://UnreviewedFlagMarks`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-02T21-01-30-430Z_01a2388f-fdbe-7633-94b9-2bd42c5fae5e/UnreviewedFlagMarks.md), collected 2026-12-03T09:29:17.054Z.

{
  "summary": "`yamt_reviewed::unreviewed_paths(reviewed_dir, &ReviewOf, &Range) -> Result<Vec<String>>` now exists and is re-exported from `lib.rs`. It lists the paths whose mark is not `Reviewed`, in `Range::entries` order. It reads `reviewed.json` without the lock and writes nothing. It uses the same private `review_folder` and `classified` as `open`, and decides each mark with a `match` that names every case. The TS `isReviewed` is now a `switch` with a `never` default. Five Rust tests and a three-row TS table test were added.",
  "files_changed": [
    "crates/reviewed/src/store.rs",
    "crates/reviewed/src/lib.rs",
    "crates/reviewed/tests/reviewed.rs",
    "crates/reviewed/tests/unreviewed/mod.rs",
    "crates/reviewed/AGENTS.md",
    "frontend/src/ui/rangeReviewed.ts",
    "frontend/src/ui/rangeReviewed.test.ts"
  ],
  "tests_added": [
    {
      "name": "unreviewed::unreviewed_paths_are_the_unmarked_and_changed_files_in_list_order",
      "proves": "Marks a.txt, b.txt and bin.dat, then commits a change to a.txt and a new new.txt. Answer is exactly [a.txt, gone.txt, new.txt], in entries order."
    },
    {
      "name": "unreviewed::unreviewed_paths_without_a_marks_folder_are_every_listed_path_and_create_nothing",
      "proves": "With no folder, the answer is every listed path; neither the review folder nor anything in the data dir is created."
    },
    {
      "name": "unreviewed::unreviewed_paths_leave_the_marks_folder_byte_for_byte",
      "proves": "Folder has a mark on a path no longer listed (b.txt renamed to c.txt), an orphan texts/ file and no lock file. After the call every file is byte-identical, no lock file exists, and the answer is [bin.dat, c.txt, gone.txt]."
    },
    {
      "name": "unreviewed::unreviewed_paths_do_not_wait_for_a_window_s_lock",
      "proves": "The test holds the folder's `lock` with `File::lock`; the call returns the same answer within 10 s (`recv_timeout`, so the test fails instead of hanging)."
    },
    {
      "name": "unreviewed::unreviewed_paths_refuse_a_newer_or_broken_file_by_name",
      "proves": "`{\"format\":2}` gives `NewerFormat { format: 2 }` and `{` gives `Broken`, both naming reviewed.json. The file is unchanged and is the only entry in the folder."
    },
    {
      "name": "rangeReviewed.test.ts is_reviewed_is_true_only_for_a_reviewed_mark (3 rows)",
      "proves": "`isReviewed` is true for \"reviewed\" and false for \"changedSinceReview\" and for no mark."
    }
  ],
  "smoke_evidence": [
    {
      "command": "cargo test -p yamt-reviewed",
      "observed": "test unreviewed::unreviewed_paths_are_the_unmarked_and_changed_files_in_list_order ... ok / ..._without_a_marks_folder_... ok / ..._do_not_wait_for_a_window_s_lock ... ok / ..._leave_the_marks_folder_byte_for_byte ... ok / ..._refuse_a_newer_or_broken_file_by_name ... ok; test result: ok. 31 passed; 0 failed"
    },
    {
      "command": "cargo fmt --all --check; echo fmt=$?",
      "observed": "fmt=0"
    },
    {
      "command": "cargo clippy --workspace --all-targets -- -D warnings",
      "observed": "Finished `dev` profile [unoptimized + debuginfo] target(s) in 38.23s (no warnings or errors)"
    },
    {
      "command": "just arch-check",
      "observed": "arch-check: ok"
    },
    {
      "command": "pnpm -C frontend test rangeReviewed",
      "observed": "Test Files  1 passed (1); Tests  18 passed (18)"
    },
    {
      "command": "pnpm -C frontend typecheck",
      "observed": "$ vue-tsc -b (no errors)"
    },
    {
      "command": "pnpm -C frontend lint",
      "observed": "$ oxlint --type-aware && eslint --max-warnings 0 \"src/**/*.vue\" (no output, no errors)"
    }
  ],
  "mutation": {
    "command": "just mutants HEAD: Rust 5 mutants (4 caught, 1 unviable, 0 missed); TS rangeReviewed.ts 75 killed, 0 survived, 2 no coverage, score 97.40%",
    "survivors": [
      "frontend/src/ui/rangeReviewed.ts:61 default branch emptied (NoCoverage, 2 mutants) — gate-covered: `mark` is `never` there, so a new ReviewMark variant fails `pnpm -C frontend typecheck`"
    ]
  },
  "acceptance_not_run": [],
  "deviations_from_brief": [
    "Put the Rust tests in `tests/unreviewed/mod.rs`, a module of `tests/reviewed.rs` like `stored_file/`. A separate integration-test binary would compile `fixture` on its own and warn about its unused helpers. `tests/reviewed.rs` itself only gains `mod unreviewed;`.",
    "The TS table test uses `test.each` over three rows. It builds a `ReviewMarks` map from the seeded fixture's entry ids."
  ],
  "open_risks": [
    {
      "location": "crates/reviewed/tests/unreviewed/mod.rs:111",
      "risk": "The lock test spawns a thread that waits at most 10 s (LOCK_WAIT). If a regression takes the lock, the test fails, but the blocked thread stays until the test process exits."
    }
  ]
}
