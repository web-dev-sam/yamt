use super::through_glab::{open, opens_each, run_with_fakes};
use super::*;
use crate::frontend_log::tests::logged;
use crate::merge_requests::activity::activity_reply;

const SCENARIO: &str = "mr-activity";
const READ_TEST: &str = "merge_requests::tests::activity::read_activity_replies_on_paths_glab";
const LOG_TEST: &str = "merge_requests::tests::activity::the_log_line_on_paths_glab";
const SHOWN: [u32; 7] = [110, 109, 108, 107, 106, 105, 104];
const SAMS_REPLY: &str =
    "https://gitlab.example/taskboard/taskboard/-/merge_requests/110#note_11008";
const ANNAS_NOTE: &str =
    "https://gitlab.example/taskboard/taskboard/-/merge_requests/110#note_11007";

#[test]
fn read_activity_answers_through_the_command() {
    run_with_fakes(READ_TEST, SCENARIO);
}

#[test]
#[ignore = "run by read_activity_answers_through_the_command"]
fn read_activity_replies_on_paths_glab() {
    let window = open_window_in(gitlab_repo());
    let not_offered = json!({ "kind": "notOffered" });
    assert_eq!(open(&window, SAMS_REPLY), not_offered);

    let args = json!({ "username": "sam", "iids": SHOWN });
    let rows = invoke(&window, "read_activity", args).unwrap();

    let reply = json!({
        "at": "2026-12-23T11:00:00Z",
        "what": {
            "kind": "comment",
            "role": "replied",
            "place": { "kind": "file", "path": "src/board/card.ts", "line": 12 },
            "text": "Yes, from the day after it is due.",
            "page": SAMS_REPLY,
        },
    });
    assert_eq!(rows[0]["iid"], 110);
    assert_eq!(rows[0]["answer"]["kind"], "read");
    assert_eq!(rows[0]["answer"]["entries"][5], reply);
    let absent = json!({ "kind": "failed", "message": "GitLab sent no merge request !107" });
    assert_eq!(rows[3], json!({ "iid": 107, "answer": absent }));
    assert_eq!(open(&window, ANNAS_NOTE), not_offered);
    opens_each(&window, &[SAMS_REPLY]);
}

#[test]
fn no_gitlab_project_fails_each_asked_row() {
    let plain = TempDir::new().unwrap();
    git_ok(plain.path(), &["init", "-q"]).unwrap();
    let window = open_window_in(plain);
    let iids = [
        MergeRequestIid(110),
        MergeRequestIid(109),
        MergeRequestIid(110),
    ];

    let rows = activity_reply(&window.webview.state(), None, "sam", &iids);

    let failed = json!({ "kind": "failed", "message": NO_PROJECT });
    let expected = json!([{ "iid": 110, "answer": failed }, { "iid": 109, "answer": failed }]);
    assert_eq!(serde_json::to_value(rows).unwrap(), expected);
}

#[test]
fn a_read_logs_its_counts_and_score_but_no_name_body_or_address() {
    run_with_fakes(LOG_TEST, SCENARIO);
}

#[test]
#[ignore = "run by a_read_logs_its_counts_and_score_but_no_name_body_or_address"]
fn the_log_line_on_paths_glab() {
    let window = open_window_in(gitlab_repo());

    let iids = SHOWN.map(MergeRequestIid);
    let reply = || activity_reply(&window.webview.state(), Glab::find().as_ref(), "sam", &iids);
    let (_, log) = logged(reply);

    let lines: Vec<&str> = log.lines().filter(|line| line.contains(" INFO ")).collect();
    let asked = " INFO yamt_merge_requests::project: asked glab for the login and the project outcome=\"found\"";
    let line = " INFO yamt_merge_requests::activity: read one person's activity on merge requests asked=7 \
                answered=6 failed=1 entries=19 unreadable=0 pages=6 queries=2 score=109 limit=250";
    assert_eq!(lines, [asked, line], "{log}");
}
