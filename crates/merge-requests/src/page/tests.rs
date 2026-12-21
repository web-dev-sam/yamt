use serde_json::{Value, json};

use super::*;
use crate::{
    BlockedReason, ConflictCount, Label, LabelColors, NotCountedReason, Person, PersonPicture,
    Readiness, ReviewState, Reviewer,
};

const ORIGIN: &str = "https://gitlab.example";
const FULL_PATH: &str = "taskboard/taskboard";
const WEB_PATH: &str = "/taskboard/taskboard";
const PAGE_1: &[u8] = include_bytes!("../../../../tests/glab/merge-requests/graphql-page-1.json");
const PAGE_2: &[u8] = include_bytes!("../../../../tests/glab/merge-requests/graphql-page-2.json");
const CONFLICTS_PAGE: &[u8] =
    include_bytes!("../../../../tests/glab/mr-conflicts/graphql-page-1.json");

fn person(username: &str, name: &str) -> Person {
    Person {
        username: username.to_owned(),
        name: name.to_owned(),
        picture: PersonPicture::None,
    }
}

fn reviewer(username: &str, name: &str, state: ReviewState) -> Reviewer {
    Reviewer {
        person: person(username, name),
        state,
    }
}

fn uncoloured(title: &str) -> Label {
    Label {
        title: title.to_owned(),
        colors: None,
    }
}

fn taskboard(web_origin: Option<&str>) -> Project {
    Project {
        full_path: FULL_PATH.to_owned(),
        web_path: WEB_PATH.to_owned(),
        web_origin: web_origin.map(str::to_owned),
    }
}

fn job(name: &str, allow_failure: bool, id: u32) -> FailedJob {
    let page = format!("https://gitlab.example/taskboard/taskboard/-/jobs/{id}");
    FailedJob {
        name: name.to_owned(),
        stage: "test".to_owned(),
        allow_failure,
        page: Some(WebPage(page)),
    }
}

/// !13 of the recorded first page.
fn snooze_a_reminder() -> MergeRequestRow {
    let failed = Pipeline {
        status: CiStatus::Failed,
        failed_jobs: vec![job("lint", true, 302), job("unit tests", false, 301)],
        more_failed_jobs: false,
    };
    MergeRequestRow {
        iid: MergeRequestIid(13),
        title: "Snooze a reminder".to_owned(),
        has_description: false,
        created_at: "2026-10-28T09:15:00Z".to_owned(),
        draft: false,
        author: None,
        assignees: vec![person("sam", "Sam Doe")],
        reviewers: vec![reviewer("anna", "Anna Berg", ReviewState::Requested)],
        labels: vec![uncoloured("reminders"), uncoloured("ui")],
        open_discussions: 0,
        approved_by: Vec::new(),
        may_rerequest: false,
        pipeline: Some(failed),
        page: Some(WebPage(
            "https://gitlab.example/taskboard/taskboard/-/merge_requests/13".to_owned(),
        )),
        size: Some(size(64, 9, 4)),
        readiness: blocked(BlockedReason::PipelineMustPass),
        source_branch: "snooze".to_owned(),
        from_fork: false,
    }
}

/// A node with GitLab's non-null fields, then `fields` over them.
fn node_with(fields: &Value) -> Value {
    let mut node = json!({ "iid": "4", "title": "t", "createdAt": "2026-01-01T00:00:00Z", "draft": false,
        "conflicts": false, "sourceBranch": "feature/login-form", "targetBranch": "main",
        "sourceProjectId": 1, "targetProjectId": 1 });
    for (name, value) in fields.as_object().unwrap() {
        node[name] = value.clone();
    }
    node
}

fn readiness(status: Option<&str>, conflicts: bool, draft: bool) -> Readiness {
    GitLabMerge::read(status, conflicts, draft).readiness()
}

fn row_with(fields: &Value) -> MergeRequestRow {
    let page = last_page_of(&json!([node_with(fields)])).unwrap();
    page.rows.into_iter().next().unwrap()
}

/// GitLab's conflict, its lines not counted until the local check reports.
fn conflicts(also: &[BlockedReason]) -> Readiness {
    Readiness::Conflicts {
        also: also.to_vec(),
        count: ConflictCount::NotCounted {
            why: NotCountedReason::Checking,
        },
    }
}

fn blocked(reason: BlockedReason) -> Readiness {
    Readiness::Blocked { reason }
}

#[test]
fn a_description_of_white_space_or_none_is_no_description() {
    let described =
        |description: Value| row_with(&json!({ "description": description })).has_description;

    assert!(described(json!("Fixes the label colours.")));
    assert!(described(json!("  <!-- only a comment -->  ")));
    assert!(!described(json!("  \n \t")));
    assert!(!described(json!("")));
    assert!(!described(Value::Null));
    assert!(!row_with(&json!({})).has_description);
}

fn size(additions: u32, deletions: u32, files: u32) -> ChangeSize {
    ChangeSize {
        additions,
        deletions,
        files,
    }
}

fn answer(nodes: &Value, page_info: &Value) -> Vec<u8> {
    let page = json!({ "data": { "currentUser": null, "project": { "mergeRequests": {
        "pageInfo": page_info, "nodes": nodes } } } });
    page.to_string().into_bytes()
}

fn last_page_of(nodes: &Value) -> Result<ParsedPage, String> {
    let page_info = json!({ "hasNextPage": false, "endCursor": null });
    parsed(&answer(nodes, &page_info), &taskboard(Some(ORIGIN)))
}

fn status_of(row: &MergeRequestRow) -> Option<CiStatus> {
    row.pipeline.as_ref().map(|pipeline| pipeline.status)
}

#[test]
fn a_recorded_page_gives_its_rows_the_user_the_cursor_and_the_complexity() {
    let page = parsed(PAGE_1, &taskboard(Some(ORIGIN))).unwrap();

    assert_eq!(page.me.as_deref(), Some("sam"));
    assert_eq!(page.next.as_deref(), Some("page-2"));
    let complexity = Complexity {
        score: 119,
        limit: 250,
    };
    assert_eq!(page.complexity, Some(complexity));
    let iids: Vec<u32> = page.rows.iter().map(|row| row.iid.0).collect();
    assert_eq!(iids, [13, 12, 11]);
    assert_eq!(page.rows[0], snooze_a_reminder());
    let passed = &page.rows[1];
    assert_eq!((passed.open_discussions, passed.approved_by.len()), (1, 2));
    assert_eq!(status_of(passed), Some(CiStatus::Passed));
    let draft = &page.rows[2];
    assert!(draft.draft);
    assert_eq!(draft.title, "Draft: Move reminders to the settings page");
    let readiness: Vec<&Readiness> = page.rows.iter().map(|row| &row.readiness).collect();
    let conflicting_draft = conflicts(&[BlockedReason::Draft]);
    assert_eq!(readiness[1..], [&Readiness::Ready, &conflicting_draft]);
}

#[test]
fn the_last_page_has_no_cursor_and_a_row_without_a_pipeline_has_none() {
    let page = parsed(PAGE_2, &taskboard(Some(ORIGIN))).unwrap();

    assert_eq!(page.next, None);
    assert_eq!(page.rows[0].pipeline, None);
    assert_eq!(status_of(&page.rows[1]), Some(CiStatus::Manual));
    assert_eq!(page.rows[1].approved_by.len(), 1);
    assert_eq!(page.rows[0].readiness, Readiness::NeedsRebase);
    assert_eq!(page.rows[0].size, None);
    assert_eq!(page.rows[1].readiness, Readiness::Checking);
    assert_eq!(
        (page.rows[0].from_fork, page.rows[1].from_fork),
        (false, true)
    );
}

#[test]
fn without_an_https_origin_no_row_and_no_job_has_a_page() {
    let page = parsed(PAGE_1, &taskboard(None)).unwrap();

    let pipeline = page.rows[0].pipeline.as_ref().unwrap();
    let pages: Vec<_> = pipeline.failed_jobs.iter().map(|job| &job.page).collect();
    assert_eq!(pages, [&None, &None]);
    assert!(page.rows.iter().all(|row| row.page.is_none()));
}

#[test]
fn on_a_gitlab_under_a_sub_path_a_row_s_page_keeps_the_sub_path() {
    let project = Project {
        web_path: format!("/gitlab{WEB_PATH}"),
        ..taskboard(Some(ORIGIN))
    };

    let page = parsed(PAGE_1, &project).unwrap();

    let expected = "https://gitlab.example/gitlab/taskboard/taskboard/-/merge_requests/13";
    assert_eq!(
        page.rows[0].page.as_ref().map(WebPage::as_str),
        Some(expected)
    );
}

#[test]
fn null_fields_are_empty_or_zero_and_more_failed_jobs_than_asked_are_flagged() {
    let node = node_with(
        &json!({ "labels": null, "assignees": null, "reviewers": null, "approvedBy": null,
        "resolvableDiscussionsCount": null, "resolvedDiscussionsCount": null,
        "headPipeline": { "status": "CANCELING", "jobs": { "pageInfo": { "hasNextPage": true },
            "nodes": [{ "name": "e2e", "allowFailure": false, "webPath": "/a/-/jobs/x", "stage": null }] } } }),
    );
    let page = last_page_of(&json!([node])).unwrap();

    let row = &page.rows[0];
    assert_eq!((row.open_discussions, row.approved_by.len()), (0, 0));
    assert!(row.labels.is_empty() && row.assignees.is_empty() && row.reviewers.is_empty());
    assert_eq!(row.author, None);
    let expected = Pipeline {
        status: CiStatus::Canceled,
        failed_jobs: vec![FailedJob {
            name: "e2e".to_owned(),
            stage: String::new(),
            allow_failure: false,
            page: None,
        }],
        more_failed_jobs: true,
    };
    assert_eq!(row.pipeline, Some(expected));
    assert_eq!(page.me, None);
    assert_eq!(page.complexity, None);
}

#[test]
fn open_discussions_are_resolvable_minus_resolved_never_negative() {
    assert_eq!(open_discussions(Some(3), Some(1)), 2);
    assert_eq!(open_discussions(Some(1), None), 1);
    assert_eq!(open_discussions(None, Some(2)), 0);
    assert_eq!(open_discussions(Some(2), Some(5)), 0);
    assert_eq!(open_discussions(Some(i64::MAX), Some(-1)), u32::MAX);
}

#[test]
fn every_gitlab_pipeline_status_folds_into_one_of_seven_and_an_unknown_one_is_pending() {
    let statuses = [
        ("SUCCESS", CiStatus::Passed),
        ("FAILED", CiStatus::Failed),
        ("RUNNING", CiStatus::Running),
        ("CREATED", CiStatus::Pending),
        ("WAITING_FOR_RESOURCE", CiStatus::Pending),
        ("PREPARING", CiStatus::Pending),
        ("WAITING_FOR_CALLBACK", CiStatus::Pending),
        ("PENDING", CiStatus::Pending),
        ("SCHEDULED", CiStatus::Pending),
        ("CANCELED", CiStatus::Canceled),
        ("CANCELING", CiStatus::Canceled),
        ("SKIPPED", CiStatus::Skipped),
        ("MANUAL", CiStatus::Manual),
        ("BLOCKED", CiStatus::Pending),
    ];
    for (gitlab, shown) in statuses {
        assert_eq!(ci_status(gitlab), shown, "{gitlab}");
    }
}

#[test]
fn graphql_errors_are_gitlab_s_first_message_even_beside_data() {
    let too_complex = "Query has complexity of 260, which exceeds max complexity of 250";
    let refused = json!({ "errors": [{ "message": too_complex }, { "message": "second" }],
        "data": { "project": null } });

    let page = parsed(refused.to_string().as_bytes(), &taskboard(Some(ORIGIN)));

    assert_eq!(page.err().as_deref(), Some(too_complex));
}

#[test]
fn an_answer_without_data_project_cursor_or_number_is_an_error_not_a_page() {
    let no_cursor = json!({ "hasNextPage": true, "endCursor": null });
    let no_project = json!({ "data": { "project": null } }).to_string();
    let no_merge_requests = json!({ "data": { "project": { "mergeRequests": null } } }).to_string();
    let bad_iid = json!([node_with(&json!({ "iid": "!4" }))]);
    let error = |answer: &[u8]| parsed(answer, &taskboard(Some(ORIGIN))).err();

    assert_eq!(error(b"{}").as_deref(), Some(NO_DATA));
    assert_eq!(error(no_project.as_bytes()).as_deref(), Some(NO_PROJECT));
    let no_list = error(no_merge_requests.as_bytes());
    assert_eq!(no_list.as_deref(), Some(NO_PROJECT));
    let no_next = error(&answer(&json!([]), &no_cursor));
    assert_eq!(no_next.as_deref(), Some(NO_CURSOR));
    let bad = last_page_of(&bad_iid).err();
    let expected = r#"GitLab sent "!4" as a merge request number"#;
    assert_eq!(bad.as_deref(), Some(expected));
    assert!(error(b"<html>").is_some());
}

/// GitLab's 24 `DetailedMergeStatus` values and what each folds to.
fn merge_status_table() -> [(&'static str, Readiness); 24] {
    use BlockedReason::{
        Approvals, ChangesRequested, Dependencies, Discussions, Draft, JiraIssue, LockedFiles,
        LockedPaths, MergeTime, NotOpen, PipelineMustPass, PipelineRunning, SecurityPipelines,
        SecurityPolicies, SourceBranch, StatusChecks, TitleRule,
    };
    [
        ("MERGEABLE", Readiness::Ready),
        ("CONFLICT", conflicts(&[])),
        ("NEED_REBASE", Readiness::NeedsRebase),
        ("CHECKING", Readiness::Checking),
        ("UNCHECKED", Readiness::Checking),
        ("PREPARING", Readiness::Checking),
        ("APPROVALS_SYNCING", Readiness::Checking),
        ("DRAFT_STATUS", blocked(Draft)),
        ("DISCUSSIONS_NOT_RESOLVED", blocked(Discussions)),
        ("NOT_APPROVED", blocked(Approvals)),
        ("CI_MUST_PASS", blocked(PipelineMustPass)),
        ("CI_STILL_RUNNING", blocked(PipelineRunning)),
        ("REQUESTED_CHANGES", blocked(ChangesRequested)),
        ("BLOCKED_STATUS", blocked(Dependencies)),
        ("EXTERNAL_STATUS_CHECKS", blocked(StatusChecks)),
        ("JIRA_ASSOCIATION", blocked(JiraIssue)),
        ("LOCKED_LFS_FILES", blocked(LockedFiles)),
        ("LOCKED_PATHS", blocked(LockedPaths)),
        ("MERGE_TIME", blocked(MergeTime)),
        ("NOT_OPEN", blocked(NotOpen)),
        ("COMMITS_STATUS", blocked(SourceBranch)),
        ("SECURITY_POLICIES_VIOLATIONS", blocked(SecurityPolicies)),
        ("SECURITY_POLICY_PIPELINE_CHECK", blocked(SecurityPipelines)),
        ("TITLE_NOT_MATCHING", blocked(TitleRule)),
    ]
}

fn unknown_status() -> BlockedReason {
    BlockedReason::Other {
        status: "MERGE_TRAIN_STUCK".to_owned(),
    }
}

#[test]
fn every_gitlab_merge_status_folds_as_the_table_null_is_checking_and_an_unknown_one_blocks() {
    for (gitlab, folded) in merge_status_table() {
        assert_eq!(readiness(Some(gitlab), false, false), folded, "{gitlab}");
    }
    let unknown = readiness(Some("MERGE_TRAIN_STUCK"), false, false);
    assert_eq!(unknown, blocked(unknown_status()));
    let missing = row_with(&json!({ "detailedMergeStatus": null }));
    assert_eq!(missing.readiness, Readiness::Checking);
}

#[test]
fn a_conflict_flag_or_status_comes_first_with_the_status_s_blocker_then_a_draft() {
    use BlockedReason::{Discussions, Draft, PipelineMustPass};
    let cases: [(Option<&str>, bool, &[BlockedReason]); 9] = [
        (Some("DRAFT_STATUS"), true, &[Draft]),
        (Some("CI_MUST_PASS"), true, &[PipelineMustPass, Draft]),
        (Some("DISCUSSIONS_NOT_RESOLVED"), false, &[Discussions]),
        (Some("MERGEABLE"), false, &[]),
        (Some("MERGEABLE"), true, &[Draft]),
        (Some("CHECKING"), false, &[]),
        (Some("NEED_REBASE"), false, &[]),
        (None, false, &[]),
        (Some("MERGE_TRAIN_STUCK"), false, &[unknown_status()]),
    ];
    for (status, draft, also) in cases {
        let folded = readiness(status, true, draft);
        assert_eq!(folded, conflicts(also), "{status:?}");
    }
    assert_eq!(readiness(Some("CONFLICT"), false, false), conflicts(&[]));
    assert_eq!(
        readiness(Some("CONFLICT"), false, true),
        conflicts(&[Draft])
    );
    assert_eq!(readiness(Some("DRAFT_STATUS"), false, true), blocked(Draft));
}

#[test]
fn a_size_sums_each_file_s_counts_and_counts_the_files() {
    let files = json!([
        { "additions": 10, "deletions": 2 },
        { "additions": 0, "deletions": 5 },
        { "additions": 7, "deletions": 0 }
    ]);
    let counted = row_with(&json!({ "diffStats": files }));
    assert_eq!(counted.size, Some(size(17, 7, 3)));
}

#[test]
fn no_files_and_no_diff_refs_is_no_size() {
    assert_eq!(row_with(&json!({ "diffStats": [] })).size, None);
    assert_eq!(
        row_with(&json!({ "diffStats": [], "diffRefs": null })).size,
        None
    );
    assert_eq!(row_with(&json!({ "diffStats": null })).size, None);
    assert_eq!(row_with(&json!({})).size, None);
}

#[test]
fn an_empty_diff_with_diff_refs_is_a_zero_size() {
    let diff_refs = json!({ "baseSha": "1732ffd14f9df9ea3b85433dc1fbacbc2260fe85" });
    let empty = row_with(&json!({ "diffStats": [], "diffRefs": diff_refs }));
    assert_eq!(empty.size, Some(size(0, 0, 0)));
    let unsent = row_with(&json!({ "diffStats": null, "diffRefs": diff_refs }));
    assert_eq!(unsent.size, Some(size(0, 0, 0)));
}

#[test]
fn files_count_whatever_diff_refs_says() {
    let files = json!([{ "additions": 3, "deletions": 1 }, { "additions": 2, "deletions": 0 }]);
    for diff_refs in [json!(null), json!({ "baseSha": "1732ffd" })] {
        let counted = row_with(&json!({ "diffStats": files, "diffRefs": diff_refs }));
        assert_eq!(counted.size, Some(size(5, 1, 2)), "{diff_refs}");
    }
}

#[test]
fn a_negative_count_is_0_a_huge_sum_saturates_and_another_or_no_source_project_is_a_fork() {
    let files = json!([
        { "additions": -3, "deletions": 7 },
        { "additions": 4, "deletions": 5_000_000_000_i64 },
        { "additions": 2, "deletions": 1 }
    ]);
    let counted = row_with(&json!({ "diffStats": files }));
    assert_eq!(counted.size, Some(size(6, u32::MAX, 3)));
    assert!(!counted.from_fork);
    assert!(row_with(&json!({ "sourceProjectId": 2, "targetProjectId": 1 })).from_fork);
    assert!(row_with(&json!({ "sourceProjectId": null })).from_fork);
}

#[test]
fn each_row_carries_its_source_branch_as_sent_a_fork_s_bare_name_included() {
    let first = parsed(PAGE_1, &taskboard(Some(ORIGIN))).unwrap();
    let last = parsed(PAGE_2, &taskboard(Some(ORIGIN))).unwrap();
    let branches: Vec<(&str, bool)> = first
        .rows
        .iter()
        .chain(&last.rows)
        .map(|row| (row.source_branch.as_str(), row.from_fork))
        .collect();

    let expected = [
        ("snooze", false),
        ("feature", false),
        ("reminder-settings", false),
        ("archive-finished-boards", false),
        ("deploy-previews", true),
    ];
    assert_eq!(branches, expected);
}

#[test]
fn a_node_without_a_source_branch_fails_the_page() {
    let mut node = node_with(&json!({}));
    node.as_object_mut().unwrap().remove("sourceBranch");

    let error = last_page_of(&json!([node])).err().unwrap();

    assert!(error.contains("sourceBranch"), "{error}");
}

#[test]
fn each_row_s_check_input_holds_its_target_its_head_and_gitlab_s_answer_and_an_odd_head_is_none() {
    let head = "68075ed9dc8296e9f4c67b6917d879bb0b90d163";
    let nodes = json!([
        node_with(
            &json!({ "iid": "5", "targetBranch": "develop", "diffHeadSha": head,
            "detailedMergeStatus": "CONFLICT" })
        ),
        node_with(&json!({ "iid": "6", "diffHeadSha": "68075ed" })),
        node_with(&json!({ "iid": "7", "diffHeadSha": null })),
    ]);

    let page = last_page_of(&nodes).unwrap();

    let expected = [
        RowToCheck {
            iid: MergeRequestIid(5),
            target_branch: "develop".to_owned(),
            head: Some(Oid::parse(head).unwrap()),
            gitlab: GitLabMerge::read(Some("CONFLICT"), false, false),
        },
        RowToCheck {
            iid: MergeRequestIid(6),
            target_branch: "main".to_owned(),
            head: None,
            gitlab: GitLabMerge::read(None, false, false),
        },
        RowToCheck {
            iid: MergeRequestIid(7),
            target_branch: "main".to_owned(),
            head: None,
            gitlab: GitLabMerge::read(None, false, false),
        },
    ];
    assert_eq!(page.to_check, expected);
}

#[test]
fn the_mr_conflicts_scenario_s_page_folds_as_its_readme_says() {
    use BlockedReason::{Draft, PipelineMustPass};
    let page = parsed(CONFLICTS_PAGE, &taskboard(Some(ORIGIN))).unwrap();

    let rows: Vec<(u32, Readiness, bool)> = page
        .rows
        .iter()
        .map(|row| (row.iid.0, row.readiness.clone(), row.from_fork))
        .collect();

    let expected = [
        (32, conflicts(&[PipelineMustPass, Draft]), false),
        (31, conflicts(&[Draft]), false),
        (29, conflicts(&[]), false),
        (28, blocked(unknown_status()), false),
        (27, Readiness::Ready, false),
        (26, Readiness::Checking, false),
        (25, blocked(Draft), false),
        (24, Readiness::NeedsRebase, false),
        (23, conflicts(&[]), false),
        (22, conflicts(&[]), true),
        (21, conflicts(&[]), false),
    ];
    assert_eq!(rows, expected);
    assert_eq!((page.me.as_deref(), page.next), (Some("sam"), None));
    assert_eq!(page.rows[4].size, None);
    assert_eq!(page.rows[10].size, Some(size(120, 40, 6)));
}

#[test]
fn the_recorded_pages_give_the_sizes_their_summaries_gave() {
    let sizes_of = |json: &[u8]| -> Vec<Option<ChangeSize>> {
        let page = parsed(json, &taskboard(Some(ORIGIN))).unwrap();
        page.rows.into_iter().map(|row| row.size).collect()
    };
    let first = [size(64, 9, 4), size(30, 2, 2), size(120, 40, 6)];
    assert_eq!(sizes_of(PAGE_1), first.map(Some));
    assert_eq!(sizes_of(PAGE_2), [None, Some(size(5, 5, 1))]);
    let conflicts_page = [
        Some(size(75, 12, 5)),
        Some(size(210, 3, 7)),
        Some(size(8, 1, 1)),
        Some(size(44, 6, 3)),
        None,
        Some(size(31, 0, 2)),
        Some(size(18, 2, 1)),
        Some(size(96, 22, 4)),
        Some(size(52, 14, 3)),
        Some(size(27, 9, 2)),
        Some(size(120, 40, 6)),
    ];
    assert_eq!(sizes_of(CONFLICTS_PAGE), conflicts_page);
}

/// A reviewer node of `username` whose interaction is `interaction`.
fn reviewer_node(username: &str, interaction: &Value) -> Value {
    json!({ "username": username, "name": username, "avatarUrl": null, "mergeRequestInteraction": interaction })
}

fn states_of(row: &MergeRequestRow) -> Vec<ReviewState> {
    row.reviewers
        .iter()
        .map(|reviewer| reviewer.state)
        .collect()
}

#[test]
fn review_states_fold_into_four_and_an_unknown_one_is_requested() {
    use ReviewState::{Approved, ChangesRequested, Requested, Reviewed};
    let interaction = |state: &Value| json!({ "approved": false, "reviewState": state });
    let reviewers = json!({ "nodes": [
        reviewer_node("a", &interaction(&json!("UNREVIEWED"))),
        reviewer_node("b", &interaction(&json!("REVIEW_STARTED"))),
        reviewer_node("c", &interaction(&json!(null))),
        reviewer_node("d", &json!({ "approved": false })),
        reviewer_node("e", &json!(null)),
        json!({ "username": "f", "name": "f" }),
        reviewer_node("g", &interaction(&json!("REVIEWED"))),
        reviewer_node("h", &interaction(&json!("UNAPPROVED"))),
        reviewer_node("i", &interaction(&json!("APPROVED"))),
        reviewer_node("j", &interaction(&json!("REQUESTED_CHANGES"))),
        reviewer_node("k", &interaction(&json!("MERGE_TRAIN_REVIEW"))),
        reviewer_node("l", &interaction(&json!("MERGE_TRAIN_REVIEW"))),
    ] });

    let page = last_page_of(&json!([node_with(&json!({ "reviewers": reviewers }))])).unwrap();

    let expected = [
        Requested,
        Requested,
        Requested,
        Requested,
        Requested,
        Requested,
        Reviewed,
        Reviewed,
        Approved,
        ChangesRequested,
        Requested,
        Requested,
    ];
    assert_eq!(states_of(&page.rows[0]), expected);
    let unknown: Vec<&str> = page
        .unknown_review_states
        .iter()
        .map(String::as_str)
        .collect();
    assert_eq!(unknown, ["MERGE_TRAIN_REVIEW"]);
}

#[test]
fn approved_true_reads_approved_whatever_the_review_state() {
    let states = [
        json!("UNREVIEWED"),
        json!("REVIEW_STARTED"),
        json!("REVIEWED"),
        json!("UNAPPROVED"),
        json!("REQUESTED_CHANGES"),
        json!("MERGE_TRAIN_REVIEW"),
        json!(null),
    ];
    let nodes: Vec<Value> = states
        .iter()
        .map(|state| reviewer_node("chiara", &json!({ "approved": true, "reviewState": state })))
        .collect();
    let node = node_with(&json!({ "reviewers": { "nodes": nodes } }));

    let page = last_page_of(&json!([node])).unwrap();

    assert_eq!(states_of(&page.rows[0]), [ReviewState::Approved; 7]);
    assert!(page.unknown_review_states.is_empty());
}

#[test]
fn approvers_reach_the_row_by_name_and_the_count_is_their_number() {
    let approvers = json!({ "nodes": [
        { "username": "anna", "name": "Anna Berg", "avatarUrl": null },
        { "username": "sam", "name": "Sam Doe", "avatarUrl": null },
    ] });

    let row = row_with(&json!({ "approvedBy": approvers }));

    let expected = [person("anna", "Anna Berg"), person("sam", "Sam Doe")];
    assert_eq!(row.approved_by, expected);
    let json = serde_json::to_value(&row).unwrap();
    assert!(json.get("approvals").is_none(), "{json}");
    assert_eq!(json["approvedBy"].as_array().unwrap().len(), 2);
}

#[test]
fn a_label_colour_that_is_not_hex_is_no_colour() {
    let colored = |title: &str, background: &str, text: &str| Label {
        title: title.to_owned(),
        colors: Some(LabelColors {
            background: background.to_owned(),
            text: text.to_owned(),
        }),
    };
    let labels = json!({ "nodes": [
        { "title": "frontend", "color": "#428BCA", "textColor": "#FFFFFF" },
        { "title": "short", "color": "#fff", "textColor": "#0a0" },
        { "title": "odd", "color": "red", "textColor": "#FFFFFF" },
        { "title": "text", "color": "#FFFFFF", "textColor": "white" },
        { "title": "five", "color": "#12345", "textColor": "#FFFFFF" },
        { "title": "seven", "color": "#1234567", "textColor": "#FFFFFF" },
        { "title": "not hex", "color": "#GGGGGG", "textColor": "#FFFFFF" },
        { "title": "no hash", "color": "428BCA", "textColor": "#FFFFFF" },
        { "title": "css", "color": "#428BCA;background:url(x)", "textColor": "#FFFFFF" },
        { "title": "null", "color": null, "textColor": "#FFFFFF" },
        { "title": "missing", "color": "#428BCA" },
    ] });

    let row = row_with(&json!({ "labels": labels }));

    let expected = [
        colored("frontend", "#428BCA", "#FFFFFF"),
        colored("short", "#fff", "#0a0"),
        uncoloured("odd"),
        uncoloured("text"),
        uncoloured("five"),
        uncoloured("seven"),
        uncoloured("not hex"),
        uncoloured("no hash"),
        uncoloured("css"),
        uncoloured("null"),
        uncoloured("missing"),
    ];
    assert_eq!(row.labels, expected);
}

#[test]
fn a_null_author_is_none() {
    assert_eq!(row_with(&json!({ "author": null })).author, None);
    assert_eq!(row_with(&json!({})).author, None);
    let author = json!({ "username": "anna", "name": "Anna Berg", "avatarUrl": null });
    let row = row_with(&json!({ "author": author }));
    assert_eq!(row.author, Some(person("anna", "Anna Berg")));
}

#[test]
fn the_update_permission_is_may_rerequest() {
    let may = |permissions: &Value| {
        let row = row_with(&json!({ "userPermissions": permissions }));
        row.may_rerequest
    };
    assert!(may(&json!({ "updateMergeRequest": true })));
    assert!(!may(&json!({ "updateMergeRequest": false })));
    assert!(!may(&json!(null)));
    assert!(!row_with(&json!({})).may_rerequest);
}

const ANNA_AVATAR: &str = "/uploads/-/system/user/avatar/2/avatar.png";
const SAM_AVATAR: &str = "https://gitlab.example/uploads/-/system/user/avatar/1/avatar.png";
const GRAVATAR: &str =
    "https://secure.gravatar.com/avatar/205e460b479e2e5b48aec07710c08d50?s=80&d=identicon";

fn user(username: &str, avatar_url: &str) -> Value {
    json!({ "username": username, "name": username, "avatarUrl": avatar_url })
}

#[test]
fn each_person_s_uploaded_picture_is_offered_and_a_gravatar_or_none_is_not() {
    let anna_again = format!("{ANNA_AVATAR}?v=2");
    let node = node_with(&json!({
        "author": user("anna", ANNA_AVATAR),
        "assignees": { "nodes": [user("sam", SAM_AVATAR)] },
        "reviewers": { "nodes": [user("ben", GRAVATAR), user("dmitri", "https://seccdn.libravatar.org/avatar/1")] },
        "approvedBy": { "nodes": [user("anna", &anna_again)] },
    }));

    let page = last_page_of(&json!([node])).unwrap();

    let offered: Vec<(&str, &str)> = page
        .pictures
        .iter()
        .map(|picture| (picture.username.as_str(), picture.address.as_str()))
        .collect();
    let anna = format!("{ORIGIN}{ANNA_AVATAR}");
    let anna_again = format!("{ORIGIN}{anna_again}");
    let expected = [
        ("anna", anna.as_str()),
        ("sam", SAM_AVATAR),
        ("anna", &anna_again),
    ];
    assert_eq!(offered, expected);
    let row = serde_json::to_value(&page.rows[0]).unwrap();
    let pictures = [
        &row["reviewers"][0]["person"]["picture"],
        &row["reviewers"][1]["person"]["picture"],
    ];
    let gravatar = json!({ "kind": "gravatar", "address": GRAVATAR });
    assert_eq!(pictures, [&gravatar, &json!({ "kind": "none" })]);
    assert_eq!(row["author"]["picture"], json!({ "kind": "uploaded" }));
}
