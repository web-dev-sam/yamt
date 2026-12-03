# UnreviewedFlagLookup

Agent output (`agent://UnreviewedFlagLookup`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-02T21-01-30-430Z_01a2388f-fdbe-7633-94b9-2bd42c5fae5e/UnreviewedFlagLookup.md), collected 2026-12-03T09:29:17.188Z.

{
  "summary": "`merge_request_changes(repository, glab, iid) -> Result<MergeRequestChanges, OpenReply>` now exists. It does what `prepare_open` did up to resolving the range, takes no lock, and returns `MergeRequestChanges { to_open, resolved }` (new type in lib.rs, re-exported). `prepare_open` is now `merge_request_changes`, then `require_not_shown` on `changes.resolved`, then `changes.to_open`; its signature and answers are unchanged. Three acceptance tests are in tests/open.rs, and AGENTS.md describes the split.",
  "files_changed": [
    "crates/merge-requests/src/open.rs",
    "crates/merge-requests/src/lib.rs",
    "crates/merge-requests/tests/open.rs",
    "crates/merge-requests/AGENTS.md"
  ],
  "tests_added": [
    {
      "name": "the_changes_of_a_merge_request_another_window_shows_are_found_without_its_lock",
      "proves": "Lock held on MERGE_BASE..FEATURE: merge_request_changes(12) gives that spec, taskboard/taskboard, iid 12 and !12's names; prepare_open(12) gives AlreadyOpen. After the lock is dropped, prepare_open succeeds."
    },
    {
      "name": "the_changes_list_what_the_opened_window_lists",
      "proves": "changes.resolved.list() entries are non-empty and equal Resolved::resolve(to_open.root, to_open.spec).list() entries."
    },
    {
      "name": "the_changes_of_a_merge_request_whose_head_is_only_on_gitlab_are_fetched_without_a_ref",
      "proves": "Through merge_request_changes, !13's head commit is fetched, untouched() holds, and no FETCH_HEAD is written (RK40)."
    }
  ],
  "smoke_evidence": [
    {
      "command": "cargo fmt --all --check",
      "observed": "exit 0, no output"
    },
    {
      "command": "cargo clippy --workspace --all-targets -- -D warnings",
      "observed": "Finished `dev` profile ... in 22.25s (no warnings; the first run flagged assert!(!...is_empty()), which I changed to assert_ne!(listed.entries(), []))"
    },
    {
      "command": "cargo test -p yamt-merge-requests --test open",
      "observed": "test the_changes_of_a_merge_request_whose_head_is_only_on_gitlab_are_fetched_without_a_ref ... ok / test the_changes_list_what_the_opened_window_lists ... ok / test the_changes_of_a_merge_request_another_window_shows_are_found_without_its_lock ... ok / test result: ok. 16 passed; 0 failed"
    },
    {
      "command": "cargo test -p yamt-merge-requests",
      "observed": "every target `test result: ok` (223 unit, 16 open, and the rest), 0 failed. This ran before the one-line assert_ne! change; the open target passed again after it."
    },
    {
      "command": "just arch-check",
      "observed": "scripts/arch-check.sh\narch-check: ok"
    },
    {
      "command": "just mutants HEAD",
      "observed": "Found 2 mutants to test; ok Unmutated baseline; 2 mutants tested in 22s: 2 unviable (open.rs:74 and :103 `Ok(Default::default())`: the types have no Default); mutants: no TypeScript changes since HEAD"
    }
  ],
  "mutation": {
    "command": "just mutants HEAD → 2 mutants, 2 unviable, 0 missed, 0 caught",
    "survivors": []
  },
  "acceptance_not_run": [],
  "deviations_from_brief": [
    "AGENTS.md: the new description is a paragraph of its own at the end of the file, like the #195/#199 paragraphs that already extend open.rs. I did not edit the open.rs entry inside line 1, which is a single 20k-character line. The existing `prepare_open: …` entry in line 1 is still accurate: it lists the same steps."
  ],
  "open_risks": [
    {
      "location": "crates/merge-requests/src/lib.rs:219",
      "risk": "MergeRequestChanges derives nothing (yamt_range::Resolved has no Debug or Clone), so callers cannot call unwrap_err or {:?} on Result<MergeRequestChanges, _>. The CLI slice has to match on the result."
    }
  ]
}
