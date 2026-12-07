# MrConflictCountsCheckR1

Agent output (`agent://MrConflictCountsCheckR1`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-07T11-28-34-760Z_01a25043-41c8-70d7-9791-3f127c29f649/MrConflictCountsCheckR1.md), collected 2026-12-07T13:12:54.087Z.

{
  "summary": "#2638: `CheckedRow`'s type doc and `readiness` doc now say what AGENTS.md says: a row the local check changed, or a GitLab conflict it could not count, with why. #2639: merge-core has one `LineCounts::saturating_add`, used by `line_counts` and by `conflict_count.rs`; the old `add` is deleted. #2641: two new real-git tests in `tests/local_conflicts.rs` cover the `NoRemote` stop and the `GitFailed` stop from `missing_commits`. A `stopped_rows` helper now also builds the expected rows for the unreachable-remote test. No test drives `GitFailed` from `version()`; see deviations.",
  "files_changed": [
    "crates/merge-core/src/count.rs",
    "crates/merge-requests/src/conflict_count.rs",
    "crates/merge-requests/src/row.rs",
    "crates/merge-requests/tests/local_conflicts.rs"
  ],
  "tests_added": [
    {
      "name": "local_conflicts::a_checkout_without_the_projects_remote_sends_each_gitlab_conflict_as_no_remote",
      "proves": "When no remote names the project, the check sends !40, !41 and !44 as noRemote and !49 as commitsUnknown. Merges = 0, kept = 10, and the problem line is exact."
    },
    {
      "name": "local_conflicts::git_failing_to_tell_which_commits_are_local_sends_each_paired_gitlab_conflict_as_git_failed",
      "proves": "When `missing_commits` fails (cat-file dies on a bad core.compression), the check sends !40 and !41 as gitFailed and !49 as commitsUnknown. !44 stays headMoved because it left before the stop; no fetch, no merge."
    }
  ],
  "smoke_evidence": [
    {
      "command": "cargo test -p yamt-merge-core -p yamt-merge-requests",
      "observed": "Every `test result: ok`; merge-core 240 passed, including `every_sum_saturates_at_the_largest_count`. local_conflicts: 9 passed, including `a_checkout_without_the_projects_remote_sends_each_gitlab_conflict_as_no_remote ... ok` and `git_failing_to_tell_which_commits_are_local_sends_each_paired_gitlab_conflict_as_git_failed ... ok`."
    },
    {
      "command": "cargo clippy -p yamt-merge-core -p yamt-merge-requests --all-targets -- -D warnings; cargo fmt --check -p yamt-merge-core -p yamt-merge-requests",
      "observed": "`Finished dev profile` with no warnings; FMT-OK"
    },
    {
      "command": "just bindings-check",
      "observed": "Exit 1 with only the expected diff: CheckedRow's doc becomes `A row the local check changed, or a GitLab conflict it could not count, with why.` and readiness's doc becomes `Its readiness by the local merge, or GitLab's conflict with why it has no count.`"
    }
  ],
  "mutation": {
    "command": "just mutants HEAD → Found 3 mutants to test; 3 mutants tested in 48s: 2 caught, 1 unviable; no TypeScript changes",
    "survivors": []
  },
  "acceptance_not_run": [],
  "deviations_from_brief": [
    "NoRemote test: the brief suggested `git remote remove origin` inside `load_with`'s `between`. That cannot work: `gitlab_repository` reads the remotes before `between` runs, and with no GitLab remote it returns None. The test instead runs `git remote set-url origin https://gitlab.example/taskboard/other.git` before `load`.",
    "GitFailed from `version()` is not tested. `Repo::discover` resolves the git binary once, and `git version` reads no repository or config. Making it fail needs a fake git binary or a changed Repo, which would bend gitio's boundary.",
    "The expected rows of the `missing_commits` stop include !44 as headMoved, not gitFailed: it leaves at the ls-remote step, before the stop. This is the code's sweep rule, not a change to it.",
    "I also edited the test file outside the three findings: `window_lines` sums with `LineCounts::saturating_add` instead of three `+=` lines, and the unreachable-remote test reuses `stopped_rows`.",
    "`frontend/src/ipc/bindings.ts` needs regenerating (doc comments only)."
  ],
  "open_risks": [
    {
      "location": "crates/merge-requests/tests/local_conflicts.rs:334",
      "risk": "The GitFailed test depends on git behaviour checked on git 2.56.1 only: cat-file dies on a bad `core.compression` while ls-remote does not read it. If a future git changes this, the test fails loudly rather than passing wrongly."
    }
  ]
}
