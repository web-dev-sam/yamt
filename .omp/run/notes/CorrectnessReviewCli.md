# CorrectnessReviewCli

Agent output (`agent://CorrectnessReviewCli`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-02T21-01-30-430Z_01a2388f-fdbe-7633-94b9-2bd42c5fae5e/CorrectnessReviewCli.md), collected 2026-12-03T10:04:23.845Z.

{
  "verdict": "fail",
  "checked": [
    "args: !a..b stays a range; malformed !/--mr= numbers refused with exact lines; --mr=12 --mr keeps MergeRequests; DIFF_TWICE for all 8 pairs. Accepted: refusal order, !+12, the unreachable match arm.",
    "RK42: MergeRequestWindow::of equals args::parse(range_arguments) for both Ai (second_window.rs:163); prepare_open uses the page's range dir before any app is built; alreadyOpen pinned. TOCTOU open risk accepted.",
    "RK79: marks keyed by ReviewOf::MergeRequest{to_open.project, iid}, the page's --review-of; reviewed_folder(yamt_folder()) is the window's dir; cli test checks exact stdout via XDG_DATA_HOME for !12 and --mr=12.",
    "Rules 3-4: read-never-written checks no folder created and same bytes; refusal_line strips controls, all 11 variants pinned; !99/!15/broken/no-glab/no-GitLab one line; BrokenPipe exits 0 quietly; !99 binary stderr exact.",
    "yamt_folder == dirs/tauri data_dir joined yamt (window.rs:371); log OFF only for Unreviewed, YAMT_LOG still logs. Survivor lib.rs:134 init_tracing->() is killed by unreviewed_logs_when_yamt_log_asks: accepted.",
    "Fixture checked in /tmp: 531ea52..feature~1 touches 4 files, feature~1..feature 9 others, with no overlap. No tests run."
  ],
  "findings": [
    {
      "file": "src-tauri/src/unreviewed/tests.rs",
      "line": 120,
      "severity": "block",
      "rule_id": "VF7",
      "problem": "a_file_changed_since_its_mark_is_listed_again marks 531ea52..feature~1, whose 4 files the last commit never touches. The 9 expected paths are all never-marked files, so the test passes even with the changed-since-review half of rule 2 deleted. The Acceptance line has no evidence.",
      "fix": "Mark with !12's review on `5f9d381..feature~1`, which records config, docs/*, tools/* and vendor/ui at their 531ea52 contents before 9c1ba3f changes them. Assert the observed list."
    },
    {
      "file": "src-tauri/src/unreviewed/tests.rs",
      "line": 151,
      "severity": "should",
      "problem": "unreviewed() takes no range dir, so the PairLock this test holds cannot affect it. A regression making print_unreviewed call prepare_open with range_folder(yamt_folder()) would pass every test, leaving rule 3's lock-free promise unguarded.",
      "fix": "In tests/cli.rs, take PairLock in <XDG_DATA_HOME>/yamt/range on !12's resolved range before running `--mr=12 --unreviewed`, and assert the same stdout and exit 0."
    }
  ]
}
