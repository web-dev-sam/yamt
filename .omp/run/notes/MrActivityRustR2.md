# MrActivityRustR2

Agent output (`agent://MrActivityRustR2`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-31T21-12-25-171Z_01a2cdf2-6753-73bc-b30e-c504e70edacf/MrActivityRustR2.md), collected 2027-01-01T00:07:33.823Z.

{
  "summary": "Root cause: in mr-activity/graphql-page-1.json the createdAt dates did not follow the iid order. GitLab never answers that way, since the list query asks `sort: CREATED_DESC`. The window shows rows without a due date newest first (order.ts newestFirst), so it showed and asked !104…!110. I changed the seven createdAt values so each iid was created after the one below it (!104 on 2026-09-01 to !110 on 2026-10-20, each before its first note). The app now asks the batch the scenario already answers. The README says why.",
  "files_changed": [
    "tests/glab/mr-activity/graphql-page-1.json",
    "tests/glab/README.md"
  ],
  "tests_added": [],
  "smoke_evidence": [
    {
      "command": "cargo test -p yamt-merge-requests",
      "observed": "all 17 test binaries `test result: ok.` (259 unit tests, activity.rs 8 passed incl. every-kind, later page of !109, !107 absent, !104 alone failing), 0 failed"
    },
    {
      "command": "cargo tauri build --debug --no-bundle; just app-session start-app --name actr --diff --dir /tmp/yamt-actr-repo.D4Qx (origin https://gitlab.example/taskboard/taskboard.git) --glab mr-activity --mr --size 1280x800",
      "observed": "scenario -> /home/wds/.omp/wt/t0dea7e6e7/m/tests/glab/mr-activity; rows on screen: !110, !109, !108, !107, !106, !105, !104 (\"SDCard due dates!110 · created\" … \"ABTrello import fixes!104 · cr\")"
    },
    {
      "command": "click \"Show one person's activity\" → \"SDMe\" (1 week) → days field 365 + Enter; read dots/button",
      "observed": "button: \"Your activity, last 365 days. !107 was not read: glab failed: GitLab sent no merge request !107. Refresh to try again.\"; activity dots on [\"!110\",\"!109\",\"!108\",\"!105\"], matching the README's sam rows"
    },
    {
      "command": "grep iids= <session>/glab/calls.log (after sam, then Anna Berg picked)",
      "observed": "iids=[\"110\",\"109\",\"108\",\"107\",\"106\",\"105\",\"104\"] -F first=7 / iids=[\"109\"] -F first=1 -f notesAfter=n-2, repeated for anna; no \"no answer\" line. Anna: \"Anna Berg's activity on this merge request !110\" dot"
    },
    {
      "command": "just app-session stop --name actr",
      "observed": "{\"stopped\":\"actr\",\"session\":\"ended\",…\"folder\":\"removed /tmp/yamt-app-session-actr-eDta6W\"}"
    },
    {
      "command": "just mutants HEAD",
      "observed": "mutants: no Rust changes since HEAD / mutants: no TypeScript changes since HEAD"
    }
  ],
  "mutation": {
    "command": "just mutants HEAD → no Rust or TypeScript changes since HEAD (fixture + README only)",
    "survivors": []
  },
  "acceptance_not_run": [],
  "deviations_from_brief": [
    "I fixed the scenario's list page (createdAt in iid order, as GitLab assigns iids and as the query's CREATED_DESC returns them) rather than renaming the batch file. The app's order, the batch file, crates/merge-requests/tests/activity.rs and src-tauri/src/merge_requests/tests/activity.rs SHOWN (not owned) now agree on 110…104. No fake-glab routing changed. activity.rs needed no edit."
  ],
  "open_risks": [
    {
      "location": "tests/glab/mr-activity/graphql-page-1.json:20",
      "risk": "verify.md C says '1 week shows no dot', but with the session clock at 2027-01-01, sam's 1-week pick showed a dot on !110. It comes from the scenario's late-December activity times, not from this change."
    }
  ]
}
