# MrConflictCountsCheck

Agent output (`agent://MrConflictCountsCheck`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-07T11-28-34-760Z_01a25043-41c8-70d7-9791-3f127c29f649/MrConflictCountsCheck.md), collected 2026-12-07T13:02:17.967Z.

{
  "summary": "merge-tree now runs with -z --no-messages and returns the conflicted stages (MergeOutcome::Conflicts { stages }). conflict_count reads them without fetching and counts lines with Resolve's panes. Readiness::Conflicts carries count: ConflictCount. MergedPairs remembers Merged, so a second load keeps the counts. When the check ends, each undecided GitLab conflict is sent with a NotCountedReason. The scenario gains !40, and !44 and !49 change. RK80's end-to-end test passes.",
  "files_changed": [
    "crates/gitio/src/merge_tree.rs",
    "crates/gitio/src/entry.rs",
    "crates/gitio/src/blob.rs",
    "crates/gitio/src/repo.rs",
    "crates/gitio/src/run.rs",
    "crates/gitio/src/lib.rs",
    "crates/gitio/tests/local_check.rs",
    "crates/gitio/AGENTS.md",
    "crates/merge-requests/Cargo.toml",
    "crates/merge-requests/src/lib.rs",
    "crates/merge-requests/src/row.rs",
    "crates/merge-requests/src/readiness.rs",
    "crates/merge-requests/src/check.rs",
    "crates/merge-requests/src/check/merges.rs",
    "crates/merge-requests/src/check/tests.rs",
    "crates/merge-requests/src/conflict_count.rs",
    "crates/merge-requests/src/conflict_count/tests.rs",
    "crates/merge-requests/src/page/tests.rs",
    "crates/merge-requests/tests/local_conflicts.rs",
    "crates/merge-requests/AGENTS.md",
    "src-tauri/src/merge_requests/list.rs",
    "src-tauri/src/merge_requests/tests.rs",
    "scripts/local-conflicts-repo.sh",
    "tests/glab/local-conflicts/graphql-page-1.json",
    "tests/glab/README.md",
    "Cargo.lock (cargo-updated, not hand-edited)"
  ],
  "tests_added": [
    {
      "name": "gitio local_check::merge_tree_lists_the_stages_git_merge_leaves",
      "proves": "Covers a content conflict, add/add, modify/delete and a path with a space: merge_tree(a,b)'s 10 stages equal ls-files -u after merging a into b with 2/3 swapped, and equal them unswapped the other way"
    },
    {
      "name": "gitio local_check::local_blob_sizes_of_a_partial_clone_answers_none_without_fetching / local_blob_reader_of_a_partial_clone_fails_without_fetching",
      "proves": "On the partial_clone fixture, a missing blob gives None or BlobMissing, and the server's `contacted` marker never appears"
    },
    {
      "name": "gitio: local_blob_sizes_answer_each_blob_in_order_and_an_unknown_one_as_none, merge_tree::tests (2), entry is_regular_file test",
      "proves": "Sizes come back in input order; the -z output parses (a missing NUL or a message line is unexpected output); the mode type bits decide is_regular_file"
    },
    {
      "name": "merge-requests conflict_count::tests (9)",
      "proves": "Real merges: >5 paths (five shown, 2 more); link + binary not text; >8 MiB side not text; one-side-deleted files (3,2,0); source as local (2,1,2); past deadline TooSlow; unknown blob GitFailed; non-UTF-8 path; no file"
    },
    {
      "name": "merge-requests readiness::tests (3 table tests)",
      "proves": "readiness_after carries the merge's count for every MergeStatus, flag and draft; readiness is notCounted{checking}; uncounted is Some only for GitLab's own conflict"
    },
    {
      "name": "merge-requests check::tests: sweep (3), merge phase (3), leave_without_commits, paired/fetch reasons",
      "proves": "The sweep: each reason; a reason found before the stop wins; decided, non-conflict and reasonless rows are never sent. merge_and_send: decided/remembered/failed/unstarted rows, incl. a partly started phase"
    },
    {
      "name": "merge-requests tests/local_conflicts.rs (5 on the new table + the_counts_are_those_of_the_window_resolve_opens)",
      "proves": "Table and summaries; second load equals the first with merges 0; unreachable remote sends 40/41/44 remoteUnreachable, 49 commitsUnknown; RK80: Resolve + MergeSession count !40 and !42 as the check does"
    },
    {
      "name": "yamt-app a_checked_list_on_path_s_glab / two_checked_lists_on_path_s_glab / a_list_on_path_s_glab",
      "proves": "Each load sends its page and end, then 9 checked rows equal scenario_rows. The merge-requests scenario now also sends !11 (conflicting draft, no diffHeadSha) as commitsUnknown"
    }
  ],
  "smoke_evidence": [
    {
      "command": "env -u GIT_CONFIG_PARAMETERS -u GIT_CONFIG_COUNT GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1 XDG_CONFIG_HOME=/nonexistent cargo nextest run --no-fail-fast -p yamt-gitio -p yamt-merge-requests -p yamt-app",
      "observed": "Summary [   7.435s] 887 tests run: 887 passed, 62 skipped"
    },
    {
      "command": "cargo clippy -p yamt-gitio -p yamt-merge-requests -p yamt-app --all-targets -- -D warnings",
      "observed": "no warnings or errors (Finished)"
    },
    {
      "command": "cargo fmt --check -p yamt-gitio -p yamt-merge-requests -p yamt-app",
      "observed": "FMT-OK (exit 0)"
    },
    {
      "command": "just arch-check",
      "observed": "arch-check: ok"
    },
    {
      "command": "just bindings-check",
      "observed": "exit 1 as expected, diff only: + ConflictCount (counted{lines,paths,morePaths,notText} | notCounted{why}), + LineCounts {added,deleted,conflicting}, + NotCountedReason (9 kinds), Readiness.conflicts gains `count: ConflictCount`, and ListMessage's doc comment (list.rs comment, step 5)"
    },
    {
      "command": "scripts/local-conflicts-repo.sh $d/lc; git --git-dir=.git/fake-gitlab.git merge-tree --write-tree -z --no-messages release/many feature/many",
      "observed": "feature/many = ae9545a9c3304a0494a759c3a2d55a18f602c537 = refs/merge-requests/40/head; 19 stage records over 9 paths: assets/logo.bin, src/board/card.ts (1,2,3), src/many/f1..f7.ts"
    },
    {
      "command": "cargo nextest run -p yamt-merge-requests --test local_conflicts",
      "observed": "7 tests run: 7 passed (incl. the_counts_are_those_of_the_window_resolve_opens). Measured counts equal the design's [INFERENCE]: !40 added 1, deleted 1, conflicting 16, morePaths 4, notText 1; !42/!47 conflicting 4 in src/board/card.ts"
    }
  ],
  "mutation": {
    "command": "just mutants HEAD → 119 mutants tested in 13m: 2 missed, 83 caught, 31 unviable, 3 timeouts",
    "survivors": [
      "crates/merge-requests/src/conflict_count.rs:142 replace > with >= in lines_read — equivalent: Instant::now() equals a deadline only within the clock's resolution; no test can tell them apart",
      "crates/merge-requests/src/check/merges.rs:99 replace < with <= in merged_in_finishing_order — equivalent: moved, unchanged code; elapsed() is never exactly the limit (Duration::ZERO, SHORT_LIMIT tests)"
    ]
  },
  "acceptance_not_run": [],
  "deviations_from_brief": [
    "Cargo.lock changed (cargo added yamt-merge-core to yamt-merge-requests' deps and yamt-session, yamt-local-merge to its dev-deps); the orchestrator commits it, it was not hand-edited.",
    "check.rs would have exceeded 400 lines (RS6), so the merge phase moved to a new crates/merge-requests/src/check/merges.rs (merge_and_send, merged, merged_in_finishing_order). merge_and_send now takes the merge closure and the phase limit so it is unit-tested without git. merged_in_finishing_order returns usize, not u32.",
    "Crate-private additions beyond the Contract: `Tally` (the summary, each row's reason and the decided rows), `Failed { why, problem }` (a stop or a pair's failure), `leave_without_commits`, `advertised_refs`, `uncounted_rows` (the sweep). `Merged` lives in readiness.rs.",
    "Decision: when `repo.version()` itself fails, the stop's reason is `gitFailed`. The brief names reasons only for the other stops.",
    "Behaviour the sweep implies, beyond the scenario: rows with no diffHeadSha that GitLab calls conflicting are now sent as commitsUnknown in every scenario. The merge-requests scenario's !11 is the case; a_list_on_path_s_glab now expects ['page','page','end','checked'] and !11's row.",
    "run.rs: `failure` became pub(crate), and the deadline/Timeout part of run_accepting was extracted as `finished_within(command, args, stdin, timeout)`, which merge_tree now uses.",
    "Two local_conflicts tests renamed because their old names became false: …keeps_gitlabs_answer → a_head_ref_ahead_of_gitlabs_head_is_not_counted_until_it_is_gitlabs_head, and an_unreachable_remote_…_and_sends_each_gitlab_conflict_with_why. The failed-fetch test also expects !40 as fetchFailed.",
    "The partial-clone tests prove 'no fetch' with the fixture's existing `contacted` marker, which shows any server contact, not by comparing object counts.",
    "Docs beyond the brief: crate docs in both lib.rs files, and a stale AGENTS.md claim ('fake git … 2.37') fixed. The design's 'Shared edits' (architecture, ipc-contract, project-map tree.md/state.md, RK6/RK52/RK80, plan 208) are left to the docs keeper; tree.md may need check/merges.rs."
  ],
  "open_risks": [
    {
      "location": "crates/merge-requests/src/check/tests.rs only_the_rows_of_the_pairs_the_limit_kept_from_starting_leave_too_slow",
      "risk": "Timing-based like the existing scheduler tests: 150 ms merges against a 50 ms limit. On a heavily loaded runner the third pair could start before 50 ms pass and the test would fail."
    },
    {
      "location": "crates/merge-requests/src/check.rs check_conflicts (kept = rows - moving - decided)",
      "risk": "kept is now derived from the decided set, not from a counter. It equals the old figure only while iids are unique within a load, which GitLab guarantees."
    },
    {
      "location": "crates/merge-requests/src/conflict_count.rs may_be_text",
      "risk": "This restates the merge window's file rule from session open.rs (link/submodule, both sides deleted, non-UTF-8 path), as option A accepts. RK80's test pins it only for the scenario's cases; a both-sides-deleted file (rename/rename) is not exercised."
    }
  ]
}
