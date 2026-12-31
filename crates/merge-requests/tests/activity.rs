#![cfg(test)]
#![cfg(unix)]

mod fake_glab;

use std::collections::BTreeSet;

use yamt_conflict_repo::{TempDir, git_ok};
use yamt_merge_requests::{
    Activity, ActivityAnswer, ActivityEntry, CommentRole, DiscussionPlace, GitLabRepository,
    MergeRequestIid, ReadActivity, RowActivity, WebPage, gitlab_repository, read_activity,
};

use fake_glab::Fake;

const GITLAB_REMOTE: &str = "https://gitlab.example/taskboard/taskboard.git";
const SCENARIO: &str = "mr-activity";
const QUERY_START: &str = "argv: api graphql -f query=query MergeRequestActivity(";
const SHOWN: [u32; 7] = [110, 109, 108, 107, 106, 105, 104];

fn gitlab_repo() -> (TempDir, GitLabRepository) {
    let repo = TempDir::new().unwrap();
    git_ok(repo.path(), &["init", "-q"]).unwrap();
    git_ok(repo.path(), &["remote", "add", "origin", GITLAB_REMOTE]).unwrap();
    let repository = gitlab_repository(repo.path()).unwrap();
    (repo, repository)
}

fn iids(numbers: &[u32]) -> Vec<MergeRequestIid> {
    numbers
        .iter()
        .map(|&number| MergeRequestIid(number))
        .collect()
}

fn read(fake: &Fake, username: &str, numbers: &[u32]) -> ReadActivity {
    let (_repo, repository) = gitlab_repo();
    read_activity(&repository, Some(&fake.glab), username, &iids(numbers))
}

fn queries(fake: &Fake) -> Vec<String> {
    let argv = fake.logged("argv: ");
    argv.into_iter()
        .filter(|line| line.starts_with(QUERY_START))
        .collect()
}

fn entries_of(read: &ReadActivity, iid: u32) -> &[ActivityEntry] {
    let row = read.rows.iter().find(|row| row.iid == MergeRequestIid(iid));
    let Some(RowActivity {
        answer: ActivityAnswer::Read { entries },
        ..
    }) = row
    else {
        panic!("!{iid} not read: {:?}", read.rows);
    };
    entries
}

fn page(iid: u32, note: u32) -> WebPage {
    let address =
        format!("https://gitlab.example/taskboard/taskboard/-/merge_requests/{iid}#note_{note}");
    serde_json::from_value(serde_json::json!(address)).unwrap()
}

fn entry(at: &str, what: Activity) -> ActivityEntry {
    ActivityEntry {
        at: at.to_owned(),
        what,
    }
}

fn comment(role: CommentRole, place: DiscussionPlace, text: &str, page: WebPage) -> Activity {
    let page = Some(page);
    Activity::Comment {
        role,
        place,
        text: text.to_owned(),
        page,
    }
}

fn file(path: &str, line: u32) -> DiscussionPlace {
    DiscussionPlace::File {
        path: path.to_owned(),
        line: Some(line),
    }
}

fn texts(titles: &[&str]) -> Vec<String> {
    titles.iter().map(|&title| title.to_owned()).collect()
}

fn labels(added: &[&str], removed: &[&str]) -> Activity {
    Activity::Labels {
        added: texts(added),
        removed: texts(removed),
    }
}

/// sam's entries on !110 (`tests/glab/README.md` `mr-activity/`).
fn sams_110() -> Vec<ActivityEntry> {
    let titles = texts(&["Add due dates to cards", "Sort cards & lists by due date"]);
    let reviewers = "requested review from @anna and @ben".to_owned();
    let card = file("src/board/card.ts", 12);
    let reply = "Yes, from the day after it is due.";
    let resolved = Activity::Resolved {
        place: DiscussionPlace::Overview,
        page: Some(page(110, 11010)),
    };
    vec![
        entry(
            "2026-12-20T09:00:00Z",
            Activity::Commits { count: 2, titles },
        ),
        entry("2026-12-22T09:00:00Z", Activity::MarkedReady),
        entry(
            "2026-12-22T09:00:05Z",
            Activity::Reviewers { text: reviewers },
        ),
        entry(
            "2026-12-22T09:00:06Z",
            Activity::Assignees {
                text: "assigned to @sam".to_owned(),
            },
        ),
        entry("2026-12-22T09:05:00Z", Activity::EditedDescription),
        entry(
            "2026-12-23T11:00:00Z",
            comment(CommentRole::Replied, card, reply, page(110, 11008)),
        ),
        entry("2026-12-26T12:00:00Z", resolved),
        entry("2026-12-24T10:00:00Z", labels(&["frontend", "ui"], &[])),
        entry("2026-12-26T09:00:00Z", labels(&[], &["bug"])),
    ]
}

/// sam's entries on !109, its second notes page included.
fn sams_109() -> Vec<ActivityEntry> {
    let search = file("src/board/search.ts", 3);
    let started = comment(
        CommentRole::Started,
        search,
        "This drops the old index.",
        page(109, 10902),
    );
    let reply = "Titles and descriptions, please.";
    let replied = comment(
        CommentRole::Replied,
        DiscussionPlace::Overview,
        reply,
        page(109, 10906),
    );
    vec![
        entry("2026-11-03T09:00:00Z", started),
        entry("2026-11-04T09:00:00Z", Activity::Approved),
        entry("2026-11-05T09:00:00Z", Activity::Unapproved),
        entry("2026-11-05T09:01:00Z", Activity::RequestedChanges),
        entry("2026-11-05T09:02:00Z", replied),
    ]
}

/// sam's entries on !108: a folded commit note lists one new commit.
fn sams_108() -> Vec<ActivityEntry> {
    let text = "Labels should come from the board.";
    let started = comment(
        CommentRole::Started,
        DiscussionPlace::Overview,
        text,
        page(108, 10801),
    );
    let commits = Activity::Commits {
        count: 4,
        titles: texts(&["Escape <b> in label names"]),
    };
    vec![
        entry("2026-09-20T10:00:00Z", started),
        entry("2026-10-01T09:00:00Z", Activity::MarkedDraft),
        entry("2026-10-01T09:05:00Z", Activity::EditedTitle),
        entry("2026-10-02T09:00:00Z", commits),
    ]
}

/// Each entry's `kind`, and each comment's role, as the window gets them.
fn kinds(read: &ReadActivity) -> BTreeSet<String> {
    let mut kinds = BTreeSet::new();
    for row in &read.rows {
        let ActivityAnswer::Read { entries } = &row.answer else {
            continue;
        };
        for entry in entries {
            let what = serde_json::to_value(&entry.what).unwrap();
            kinds.insert(what["kind"].as_str().unwrap().to_owned());
            if let Some(role) = what["role"].as_str() {
                kinds.insert(role.to_owned());
            }
        }
    }
    kinds
}

#[test]
fn a_persons_activity_on_the_shown_rows_arrives_row_by_row() {
    let fake = Fake::new(SCENARIO);

    let read = read(&fake, "sam", &SHOWN);

    let answered: Vec<MergeRequestIid> = read.rows.iter().map(|row| row.iid).collect();
    assert_eq!(answered, iids(&SHOWN));
    assert_eq!(entries_of(&read, 110), sams_110());
    assert_eq!(entries_of(&read, 109), sams_109());
    assert_eq!(entries_of(&read, 108), sams_108());
    let absent = ActivityAnswer::Failed {
        message: "GitLab sent no merge request !107".to_owned(),
    };
    assert_eq!(read.rows[3].answer, absent);
    assert_eq!(entries_of(&read, 106), []);
    let swimlanes = file("src/swimlanes.ts", 20);
    let kept = comment(
        CommentRole::Started,
        swimlanes,
        "Keep the old limit here.",
        page(105, 10501),
    );
    assert_eq!(
        entries_of(&read, 105),
        [entry("2026-12-02T09:00:00Z", kept)]
    );
    assert_eq!(entries_of(&read, 104), []);
}

#[test]
fn every_kind_arrives_and_each_entrys_page_once() {
    let fake = Fake::new(SCENARIO);

    let read = read(&fake, "sam", &SHOWN);

    let every_kind = [
        "approved",
        "assignees",
        "comment",
        "commits",
        "editedDescription",
        "editedTitle",
        "labels",
        "markedDraft",
        "markedReady",
        "replied",
        "requestedChanges",
        "resolved",
        "reviewers",
        "started",
        "unapproved",
    ];
    assert_eq!(kinds(&read), every_kind.map(str::to_owned).into());
    let expected = [
        page(110, 11008),
        page(110, 11010),
        page(109, 10902),
        page(109, 10906),
        page(108, 10801),
        page(105, 10501),
    ];
    assert_eq!(read.pages, expected);
}

#[test]
fn a_second_notes_page_is_read_alone_and_label_events_once() {
    let fake = Fake::new(SCENARIO);

    let read = read(&fake, "anna", &SHOWN);

    let asked = queries(&fake);
    assert_eq!(asked.len(), 2, "{asked:?}");
    let batch = r#" -f fullPath=taskboard/taskboard -F iids=["110","109","108","107","106","105","104"] -F first=7"#;
    assert!(asked[0].ends_with(batch), "{asked:?}");
    let later = r#" -F iids=["109"] -F first=1 -f notesAfter=n-2"#;
    assert!(asked[1].ends_with(later), "{asked:?}");
    let search = labels(&["search"], &[]);
    let started = comment(
        CommentRole::Started,
        DiscussionPlace::Overview,
        "Search titles only, for now?",
        page(109, 10901),
    );
    let annas = [
        entry("2026-11-02T09:00:00Z", started),
        entry("2026-11-02T09:00:00Z", search),
    ];
    assert_eq!(entries_of(&read, 109), annas);
}

fn annas_110() -> Vec<ActivityEntry> {
    let card = file("src/board/card.ts", 12);
    vec![
        entry(
            "2026-12-23T10:00:00Z",
            comment(
                CommentRole::Started,
                card,
                "Should an overdue card turn red?",
                page(110, 11007),
            ),
        ),
        entry("2026-12-29T09:00:00Z", Activity::Approved),
        entry("2026-12-24T10:00:00Z", labels(&["ux"], &[])),
    ]
}

fn annas_106() -> Vec<ActivityEntry> {
    vec![
        entry(
            "2026-10-13T09:00:00Z",
            comment(
                CommentRole::Started,
                file("src/colours.ts", 8),
                "Colours come from the theme now.",
                page(106, 10601),
            ),
        ),
        entry("2026-10-16T09:00:00Z", Activity::EditedDescription),
    ]
}

fn bens_110() -> Vec<ActivityEntry> {
    let tooltip = Activity::Commits {
        count: 1,
        titles: texts(&["Fix the due date tooltip"]),
    };
    let leap = "Please add a test for 29 February.";
    vec![
        entry("2026-12-21T10:00:00Z", tooltip),
        entry(
            "2026-12-25T10:00:00Z",
            comment(
                CommentRole::Started,
                DiscussionPlace::Overview,
                leap,
                page(110, 11010),
            ),
        ),
        entry("2026-12-28T09:00:00Z", labels(&["backend"], &[])),
    ]
}

fn bens_106() -> Vec<ActivityEntry> {
    vec![
        entry(
            "2026-10-14T09:00:00Z",
            comment(
                CommentRole::Replied,
                file("src/colours.ts", 8),
                "And the dark theme?",
                page(106, 10602),
            ),
        ),
        entry("2026-10-15T09:00:00Z", Activity::Approved),
        entry("2026-10-14T09:00:00Z", labels(&["design"], &[])),
    ]
}

#[test]
fn anna_and_ben_keep_only_theirs() {
    let fake = Fake::new(SCENARIO);

    let anna = read(&fake, "anna", &SHOWN);
    let ben = read(&fake, "ben", &SHOWN);

    assert_eq!(entries_of(&anna, 110), annas_110());
    assert_eq!(entries_of(&anna, 106), annas_106());
    assert_eq!(entries_of(&anna, 104).len(), 1);
    assert_eq!(entries_of(&ben, 110), bens_110());
    assert_eq!(entries_of(&ben, 106), bens_106());
    let unassigned = Activity::Assignees {
        text: "assigned to @ben and unassigned @sam".to_owned(),
    };
    assert_eq!(
        entries_of(&ben, 105),
        [entry("2026-12-03T09:00:00Z", unassigned)]
    );
}

#[test]
fn a_failed_glab_call_fails_its_rows_with_glabs_words() {
    let fake = Fake::new(SCENARIO);

    let read = read(&fake, "sam", &[104]);

    let message = r#"glab: Post "https://gitlab.example/api/graphql": context deadline exceeded"#;
    let failed = RowActivity {
        iid: MergeRequestIid(104),
        answer: ActivityAnswer::Failed {
            message: message.to_owned(),
        },
    };
    assert_eq!(read.rows, [failed]);
    assert_eq!(read.pages, []);
}

#[test]
fn logged_out_answers_each_row() {
    let fake = Fake::new("logged-out");

    let read = read(&fake, "sam", &[110, 109]);

    let answers: Vec<&ActivityAnswer> = read.rows.iter().map(|row| &row.answer).collect();
    assert!(
        matches!(
            answers[..],
            [
                ActivityAnswer::NotLoggedIn { .. },
                ActivityAnswer::NotLoggedIn { .. }
            ]
        ),
        "{answers:?}"
    );
    assert_eq!(fake.logged("argv: "), ["argv: auth status"]);
}

#[test]
fn a_login_lost_mid_session_answers_each_row_not_logged_in() {
    let fake = Fake::new(SCENARIO);
    let (_repo, repository) = gitlab_repo();
    let logged_in = read_activity(&repository, Some(&fake.glab), "sam", &iids(&[104]));
    assert!(
        matches!(logged_in.rows[0].answer, ActivityAnswer::Failed { .. }),
        "{logged_in:?}"
    );
    fake.answered_posts(1);
    let before = fake.logged("argv: ").len();

    let read = read_activity(&repository, Some(&fake.glab), "sam", &iids(&[110, 109]));

    let answers: Vec<&ActivityAnswer> = read.rows.iter().map(|row| &row.answer).collect();
    assert!(
        matches!(
            answers[..],
            [
                ActivityAnswer::NotLoggedIn { .. },
                ActivityAnswer::NotLoggedIn { .. }
            ]
        ),
        "{answers:?}"
    );
    let argv = fake.logged("argv: ");
    assert!(argv[before].starts_with(QUERY_START), "{argv:#?}");
    assert_eq!(argv[before + 1..], ["argv: auth status"]);
}

#[test]
fn glab_missing_or_nothing_asked_runs_no_glab() {
    let fake = Fake::new(SCENARIO);
    let (_repo, repository) = gitlab_repo();

    let missing = read_activity(&repository, None, "sam", &iids(&[110, 109]));
    let nothing = read(&fake, "sam", &[]);

    let answers: Vec<&ActivityAnswer> = missing.rows.iter().map(|row| &row.answer).collect();
    assert_eq!(answers, [&ActivityAnswer::GlabMissing; 2]);
    assert_eq!(nothing.rows, []);
    assert_eq!(fake.logged("argv: "), Vec::<String>::new());
}
