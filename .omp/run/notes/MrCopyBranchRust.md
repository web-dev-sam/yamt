# MrCopyBranchRust

Agent output (`agent://MrCopyBranchRust`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-21T08-34-25-773Z_01a297bc-d96d-757b-8965-8fe0f3ad2402/MrCopyBranchRust.md), collected 2026-12-21T08:41:20.930Z.

{
  "summary": "Each `MergeRequestRow` now has `source_branch: String` (serialized as `sourceBranch`, next to `from_fork`). It is read from a new `sourceBranch` field in the list query: `Node.source_branch` is a `String` with no default, so a node without it fails the page. All 15 recorded list pages in `tests/glab` now give every node a realistic branch name. Where a details answer already names the branch, the list matches it. Fork nodes carry the bare name. `list_query`'s doc keeps the 172/250 measurement from 2026-11-04 and says the one scalar field was added after it.",
  "files_changed": [
    "crates/merge-requests/src/row.rs",
    "crates/merge-requests/src/page.rs",
    "crates/merge-requests/src/page/tests.rs",
    "crates/merge-requests/src/list.rs",
    "crates/merge-requests/src/query.rs",
    "crates/merge-requests/src/query/tests.rs",
    "crates/merge-requests/tests/list.rs",
    "crates/merge-requests/AGENTS.md",
    "tests/glab/README.md",
    "tests/glab/ci-job-log/graphql-page-1.json",
    "tests/glab/local-conflicts/graphql-page-1.json",
    "tests/glab/merge-requests-timeout/graphql-page-1.json",
    "tests/glab/merge-requests/graphql-page-1.json",
    "tests/glab/merge-requests/graphql-page-2.json",
    "tests/glab/mr-conflicts/graphql-page-1.json",
    "tests/glab/mr-description/graphql-page-1.json",
    "tests/glab/mr-discussions/graphql-page-1.json",
    "tests/glab/mr-links/graphql-page-1.json",
    "tests/glab/mr-people/graphql-page-1.json",
    "tests/glab/mr-review-mode/graphql-page-1.json",
    "tests/glab/mr-row-details/crowd/graphql-page-1.json",
    "tests/glab/mr-row-details/graphql-page-1.json",
    "tests/glab/mr-threads-refused/graphql-page-1.json",
    "tests/glab/mr-threads/graphql-page-1.json"
  ],
  "tests_added": [
    {
      "name": "page::tests::each_row_carries_its_source_branch_as_sent_a_fork_s_bare_name_included",
      "proves": "The recorded pages 1 and 2 give rows !13 `snooze`, !12 `feature`, !11, !9, and the fork !8 `deploy-previews` (from_fork true) the branch unchanged, with no prefix."
    },
    {
      "name": "page::tests::a_node_without_a_source_branch_fails_the_page",
      "proves": "A list node missing `sourceBranch` fails the page with an error naming the field. There is no default and no Option."
    },
    {
      "name": "query::tests::the_query_is_one_line_with_balanced_braces_the_failed_job_limit_and_the_merge_fields (updated)",
      "proves": "The list query asks for `sourceBranch` right before `targetBranch`."
    },
    {
      "name": "tests/list.rs detailed_rows (updated)",
      "proves": "The rows the window receives from the mr-row-details fake carry `sourceBranch` in the serialized row JSON."
    }
  ],
  "smoke_evidence": [
    {
      "command": "cargo test -p yamt-merge-requests",
      "observed": "test result: ok. 242 passed; 0 failed (unit tests); every integration binary reports ok, e.g. list `ok. 8 passed`, open `ok. 16 passed`, local_conflicts `ok. 10 passed`; no FAILED lines"
    },
    {
      "command": "cargo test -p yamt-merge-requests source_branch",
      "observed": "test page::tests::a_node_without_a_source_branch_fails_the_page ... ok\ntest page::tests::each_row_carries_its_source_branch_as_sent_a_fork_s_bare_name_included ... ok"
    },
    {
      "command": "cargo clippy -p yamt-merge-requests --all-targets",
      "observed": "Finished `dev` profile ... no warnings"
    },
    {
      "command": "cargo fmt --check",
      "observed": "no output (clean)"
    },
    {
      "command": "for f in list pages: jq '[.data.project.mergeRequests.nodes[] | [.iid,.sourceBranch]]'",
      "observed": "All 15 files parse, and every node has a sourceBranch, e.g. merge-requests page-2 [[\"9\",\"archive-finished-boards\"],[\"8\",\"deploy-previews\"]]; mr-conflicts !21 feature/due-dates, !22 feature/colours, !23 feature/clean, !29 feature/merged (these match the details answers)"
    }
  ],
  "mutation": {
    "command": "just mutants HEAD → Found 3 mutants to test; 3 mutants tested in 33s: 2 caught, 1 unviable; no TypeScript changes",
    "survivors": []
  },
  "acceptance_not_run": [],
  "deviations_from_brief": [
    "Branch names in local-conflicts are distinct per merge request (feature/card-labels, feature/due-dates, …; !40 keeps `feature/many` as the README says). The README's `feature/clean` and similar names there describe which branch tip each `diffHeadSha` is, and GitLab allows only one open merge request per source and target branch pair. So I did not reuse those names.",
    "The rows built in the `list.rs` unit test use `source_branch: format!(\"feature/{iid}\")`.",
    "I also updated `tests/glab/README.md`'s `merge-requests/` entry and `crates/merge-requests/AGENTS.md`: the list query's field list and the row's `sourceBranch` rule."
  ],
  "open_risks": [
    {
      "location": "frontend/src/ipc/fixtureMergeRequestData.ts, frontend/src/ipc/*MergeRequest*.test.ts",
      "risk": "After `just bindings`, `MergeRequestRow` requires `sourceBranch`. The hand-written frontend fixture rows and the IPC tests that build rows will fail typecheck until the web slice adds the field. [INFERENCE] I did not run the frontend."
    },
    {
      "location": "tests/glab/README.md:140",
      "risk": "One prose line is shorter than the others after my insertion. If a markdown formatter checks this file, it may want the paragraph reflowed."
    }
  ]
}
