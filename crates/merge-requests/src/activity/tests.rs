use serde_json::{Value, json};

use super::*;
use crate::discussions::DISCUSSIONS_PER_PAGE;
use crate::discussions::sample::{answer, iids, project};

const SAM: &str = "sam";
const NOTE_PAGE: &str = "https://gitlab.example/taskboard/taskboard/-/merge_requests/1#note_";

/// Note `n` on merge request 1 by `author`, in discussion `discussion`, at second `n`.
fn note(author: Option<&str>, n: u32, discussion: &str) -> Value {
    json!({
        "system": false,
        "systemNoteMetadata": null,
        "author": author.map(|username| json!({ "username": username })),
        "body": format!("note {n}"),
        "createdAt": at(n),
        "url": format!("{NOTE_PAGE}{n}"),
        "position": null,
        "discussion": { "id": discussion, "resolvedAt": null, "resolvedBy": null },
    })
}

fn system_note(author: &str, n: u32, action: &str, body: &str) -> Value {
    let mut system = note(Some(author), n, &format!("system-{n}"));
    system["system"] = json!(true);
    system["systemNoteMetadata"] = json!({ "action": action });
    system["body"] = json!(body);
    system
}

fn on_file(mut note: Value) -> Value {
    note["position"] = json!({ "filePath": "src/card.ts", "newLine": null, "oldLine": 4 });
    note
}

fn resolved_by(mut note: Value, username: &str, n: u32) -> Value {
    note["discussion"]["resolvedAt"] = json!(at(n));
    note["discussion"]["resolvedBy"] = json!({ "username": username });
    note
}

fn label_event(user: &str, action: &str, n: u32, title: Option<&str>) -> Value {
    json!({
        "action": action,
        "createdAt": at(n),
        "user": { "username": user },
        "label": title.map(|title| json!({ "title": title })),
    })
}

fn at(n: u32) -> String {
    format!("2026-12-30T10:00:{n:02}Z")
}

fn page_of(n: u32) -> Option<WebPage> {
    let project = project();
    WebPage::note(
        project.web_origin.as_deref()?,
        &project.web_path,
        MergeRequestIid(1),
        &format!("{NOTE_PAGE}{n}"),
    )
}

fn connection(nodes: &[Value], next: Option<&str>) -> Value {
    json!({ "pageInfo": { "hasNextPage": next.is_some(), "endCursor": next }, "nodes": nodes })
}

fn merge_request(iid: u32, notes: Value, label_events: Value) -> Value {
    let mut node = json!({ "iid": iid.to_string() });
    node["notes"] = notes;
    node["resourceLabelEvents"] = label_events;
    node
}

/// Merge request 1 with `notes` and `label_events`, each on one page.
fn one_page(notes: &[Value], label_events: &[Value]) -> Value {
    merge_request(1, connection(notes, None), connection(label_events, None))
}

fn as_failed(message: String) -> ActivityAnswer {
    ActivityAnswer::Failed { message }
}

fn failed(message: &str) -> ActivityAnswer {
    as_failed(message.to_owned())
}

/// A fake glab call's answer for `(iids, notes_after, labels_after)`.
type Reply = dyn Fn(&[MergeRequestIid], Option<&str>, Option<&str>) -> Result<Vec<u8>, String>;
/// A call made: `(iids, notes_after, labels_after)`.
type Call = (Vec<u32>, Option<String>, Option<String>);

/// `answered` for `asked` and `username`, each call answered by `reply`; the calls made.
fn answered_by(asked: &[u32], username: &str, reply: &Reply) -> (Answered, Vec<Call>) {
    let mut calls = Vec::new();
    let mut fetch = |iids: &[MergeRequestIid], notes: Option<&str>, labels: Option<&str>| {
        let numbers = iids.iter().map(|iid| iid.0).collect();
        calls.push((numbers, notes.map(str::to_owned), labels.map(str::to_owned)));
        reply(iids, notes, labels)
    };
    let call = answered(&iids(asked), &project(), username, &mut fetch, &as_failed);
    (call, calls)
}

/// The entries `username` gets on merge request 1 when the batch answers `node`.
fn entries_of(username: &str, node: Value) -> Vec<ActivityEntry> {
    let reply = move |_: &[MergeRequestIid], _: Option<&str>, _: Option<&str>| {
        Ok(answer(std::slice::from_ref(&node)))
    };
    let (call, _) = answered_by(&[1], username, &reply);
    let [row] = call.read.rows.as_slice() else {
        panic!("not one row: {:?}", call.read.rows);
    };
    let ActivityAnswer::Read { entries } = &row.answer else {
        panic!("not read: {row:?}");
    };
    entries.clone()
}

fn entry(n: u32, what: Activity) -> ActivityEntry {
    ActivityEntry { at: at(n), what }
}

fn comment(role: CommentRole, place: DiscussionPlace, n: u32) -> Activity {
    Activity::Comment {
        role,
        place,
        text: format!("note {n}"),
        page: page_of(n),
    }
}

fn file() -> DiscussionPlace {
    DiscussionPlace::File {
        path: "src/card.ts".to_owned(),
        line: Some(4),
    }
}

fn labels(added: &[&str], removed: &[&str]) -> Activity {
    let owned = |titles: &[&str]| titles.iter().map(|&title| title.to_owned()).collect();
    Activity::Labels {
        added: owned(added),
        removed: owned(removed),
    }
}

#[test]
fn only_the_persons_notes_and_events_are_kept() {
    let notes = [
        note(Some("anna"), 1, "d1"),
        note(Some(SAM), 2, "d2"),
        note(None, 3, "d3"),
        system_note("anna", 4, "approved", "approved this merge request"),
        system_note(SAM, 5, "approved", "approved this merge request"),
        resolved_by(note(Some("ben"), 6, "d6"), "anna", 7),
    ];
    let events = [
        label_event("anna", "ADD", 8, Some("bug")),
        label_event(SAM, "ADD", 9, Some("ui")),
    ];

    let entries = entries_of(SAM, one_page(&notes, &events));

    let expected = [
        entry(
            2,
            comment(CommentRole::Started, DiscussionPlace::Overview, 2),
        ),
        entry(5, Activity::Approved),
        entry(9, labels(&["ui"], &[])),
    ];
    assert_eq!(entries, expected);
    let annas = entries_of("anna", one_page(&notes, &events));
    let anna_kinds = [
        entry(
            1,
            comment(CommentRole::Started, DiscussionPlace::Overview, 1),
        ),
        entry(4, Activity::Approved),
        entry(
            7,
            Activity::Resolved {
                place: DiscussionPlace::Overview,
                page: page_of(6),
            },
        ),
        entry(8, labels(&["bug"], &[])),
    ];
    assert_eq!(annas, anna_kinds);
    assert_eq!(entries_of("Sam", one_page(&notes, &events)), Vec::new());
}

#[test]
fn label_events_group_by_user_and_second() {
    let events = [
        label_event(SAM, "ADD", 1, Some("ui")),
        label_event("anna", "ADD", 1, Some("bug")),
        label_event(SAM, "REMOVE", 1, Some("draft")),
        label_event(SAM, "ADD", 1, None),
        label_event(SAM, "ADD", 2, Some("frontend")),
        label_event(SAM, "ADD", 1, Some("ux")),
        label_event(SAM, "REMOVE", 3, None),
    ];

    let entries = entries_of(SAM, one_page(&[], &events));

    let expected = [
        entry(1, labels(&["ui", "ux"], &["draft"])),
        entry(2, labels(&["frontend"], &[])),
    ];
    assert_eq!(entries, expected);
}

#[test]
fn a_reply_in_anothers_thread_is_replied() {
    let notes = [
        on_file(note(Some("anna"), 1, "d1")),
        system_note(
            SAM,
            2,
            "outdated",
            "changed this line in version 2 of the diff",
        ),
        note(Some(SAM), 3, "d1"),
        note(Some(SAM), 4, "d4"),
        note(Some(SAM), 5, "d4"),
    ];

    let entries = entries_of(SAM, one_page(&notes, &[]));

    let expected = [
        entry(3, comment(CommentRole::Replied, file(), 3)),
        entry(
            4,
            comment(CommentRole::Started, DiscussionPlace::Overview, 4),
        ),
        entry(
            5,
            comment(CommentRole::Replied, DiscussionPlace::Overview, 5),
        ),
    ];
    assert_eq!(entries, expected);
}

#[test]
fn a_thread_resolved_by_the_person_is_one_resolved_entry_with_its_first_notes_place() {
    let notes = [
        resolved_by(on_file(note(Some("ben"), 1, "d1")), SAM, 9),
        resolved_by(note(Some("anna"), 2, "d1"), SAM, 9),
        resolved_by(note(Some(SAM), 3, "d1"), SAM, 9),
        resolved_by(note(Some("ben"), 4, "d4"), "anna", 8),
        system_note(SAM, 9, "discussion", "resolved all threads"),
    ];
    let node = one_page(&notes, &[]);
    let reply = move |_: &[MergeRequestIid], _: Option<&str>, _: Option<&str>| {
        Ok(answer(std::slice::from_ref(&node)))
    };

    let (call, _) = answered_by(&[1], SAM, &reply);

    let resolved = Activity::Resolved {
        place: file(),
        page: page_of(1),
    };
    let expected = [
        entry(9, resolved),
        entry(3, comment(CommentRole::Replied, file(), 3)),
    ];
    let rows = [RowActivity {
        iid: MergeRequestIid(1),
        answer: ActivityAnswer::Read {
            entries: expected.to_vec(),
        },
    }];
    assert_eq!(call.read.rows, rows);
    let pages: Vec<WebPage> = [page_of(1), page_of(3)].into_iter().flatten().collect();
    assert_eq!(call.read.pages, pages);
}

#[test]
fn a_finished_connection_is_not_read_again() {
    let first = merge_request(
        1,
        connection(&[note(Some(SAM), 1, "d1")], Some("n-2")),
        connection(&[label_event(SAM, "ADD", 2, Some("ui"))], None),
    );
    let restarted_labels = connection(&[label_event(SAM, "ADD", 2, Some("ui"))], Some("l-2"));
    let second = merge_request(
        1,
        connection(&[note(Some(SAM), 3, "d1")], None),
        restarted_labels,
    );
    let reply = move |_: &[MergeRequestIid], notes: Option<&str>, _: Option<&str>| match notes {
        None => Ok(answer(std::slice::from_ref(&first))),
        Some(_) => Ok(answer(std::slice::from_ref(&second))),
    };

    let (call, calls) = answered_by(&[1], SAM, &reply);

    let expected = [
        entry(
            1,
            comment(CommentRole::Started, DiscussionPlace::Overview, 1),
        ),
        entry(
            3,
            comment(CommentRole::Replied, DiscussionPlace::Overview, 3),
        ),
        entry(2, labels(&["ui"], &[])),
    ];
    let ActivityAnswer::Read { entries } = &call.read.rows[0].answer else {
        panic!("not read: {:?}", call.read.rows);
    };
    assert_eq!(entries, &expected);
    let asked = [
        (vec![1], None, None),
        (vec![1], Some("n-2".to_owned()), None),
    ];
    assert_eq!(calls, asked);
    assert_eq!(call.queries, 2);
}

#[test]
fn unfinished_label_events_alone_ask_with_their_cursor_alone() {
    let first = merge_request(
        1,
        connection(&[note(Some(SAM), 1, "d1")], None),
        connection(&[label_event(SAM, "ADD", 2, Some("ui"))], Some("l-2")),
    );
    let second = merge_request(
        1,
        connection(&[note(Some(SAM), 1, "d1")], Some("n-2")),
        connection(&[label_event(SAM, "REMOVE", 3, Some("ui"))], None),
    );
    let reply = move |_: &[MergeRequestIid], _: Option<&str>, labels: Option<&str>| match labels {
        None => Ok(answer(std::slice::from_ref(&first))),
        Some(_) => Ok(answer(std::slice::from_ref(&second))),
    };

    let (call, calls) = answered_by(&[1], SAM, &reply);

    let expected = [
        entry(
            1,
            comment(CommentRole::Started, DiscussionPlace::Overview, 1),
        ),
        entry(2, labels(&["ui"], &[])),
        entry(3, labels(&[], &["ui"])),
    ];
    let rows = [RowActivity {
        iid: MergeRequestIid(1),
        answer: ActivityAnswer::Read {
            entries: expected.to_vec(),
        },
    }];
    assert_eq!(call.read.rows, rows);
    let asked = [
        (vec![1], None, None),
        (vec![1], None, Some("l-2".to_owned())),
    ];
    assert_eq!(calls, asked);
}

#[test]
fn more_than_ten_pages_fails_that_row_alone() {
    let endless = |iid: u32| {
        merge_request(
            iid,
            connection(&[note(Some(SAM), 1, "d1")], Some("n-next")),
            connection(&[], None),
        )
    };
    let done = one_page(&[], &[]);
    let mut two = done.clone();
    two["iid"] = json!("2");
    let reply = move |iids: &[MergeRequestIid], _: Option<&str>, _: Option<&str>| match iids {
        [_, _] => Ok(answer(&[endless(1), two.clone()])),
        _ => Ok(answer(&[endless(1)])),
    };

    let (call, calls) = answered_by(&[1, 2], SAM, &reply);

    let answers: Vec<&ActivityAnswer> = call.read.rows.iter().map(|row| &row.answer).collect();
    let read = ActivityAnswer::Read {
        entries: Vec::new(),
    };
    assert_eq!(answers, [&failed("more than 1,000 notes"), &read]);
    assert_eq!(ACTIVITY_PAGES * DISCUSSIONS_PER_PAGE, 1_000);
    let pages = usize::try_from(ACTIVITY_PAGES).unwrap();
    assert_eq!(calls.len(), pages);
    assert_eq!(call.queries, ACTIVITY_PAGES);
}

#[test]
fn a_later_page_failing_or_without_a_cursor_fails_that_row_alone() {
    let unfinished = |iid: u32, cursor: Option<&str>| {
        let mut notes = connection(&[note(Some(SAM), 1, "d1")], cursor);
        notes["pageInfo"]["hasNextPage"] = json!(true);
        merge_request(iid, notes, connection(&[], None))
    };
    let mut three = one_page(&[], &[]);
    three["iid"] = json!("3");
    let batch = [unfinished(1, Some("n-2")), unfinished(2, None), three];
    let reply = move |iids: &[MergeRequestIid], _: Option<&str>, _: Option<&str>| match iids {
        [_] => Err("glab: timed out".to_owned()),
        _ => Ok(answer(&batch)),
    };

    let (call, _) = answered_by(&[1, 2, 3, 4], SAM, &reply);

    let answers: Vec<&ActivityAnswer> = call.read.rows.iter().map(|row| &row.answer).collect();
    let no_cursor = "GitLab says more notes or label events follow, but sent no cursor for them";
    let read = ActivityAnswer::Read {
        entries: Vec::new(),
    };
    let absent = failed("GitLab sent no merge request !4");
    assert_eq!(
        answers,
        [
            &failed("glab: timed out"),
            &failed(no_cursor),
            &read,
            &absent
        ]
    );
}

#[test]
fn a_failed_batch_fails_each_row_with_its_words() {
    let reply = |_: &[MergeRequestIid], _: Option<&str>, _: Option<&str>| {
        let errors =
            json!({ "errors": [{ "message": "Field 'resourceLabelEvents' doesn't exist" }] });
        Ok(errors.to_string().into_bytes())
    };

    let (call, calls) = answered_by(&[1, 2], SAM, &reply);

    let words = failed("Field 'resourceLabelEvents' doesn't exist");
    let answers: Vec<&ActivityAnswer> = call.read.rows.iter().map(|row| &row.answer).collect();
    assert_eq!(answers, [&words, &words]);
    assert_eq!(calls.len(), 1);
    assert_eq!(call.queries, 1);
}

#[test]
fn unreadable_commit_notes_are_counted_not_shown_and_the_batch_score_kept() {
    let notes = [
        system_note(
            SAM,
            0,
            "outdated",
            "changed this line in version 2 of the diff",
        ),
        system_note(SAM, 1, "commit", "added some commits"),
        system_note(
            SAM,
            2,
            "commit",
            "added 1 commit\n\n<ul><li>abc1234 - Fix</li></ul>",
        ),
        system_note("anna", 3, "commit", "pushed things"),
        system_note(SAM, 4, "commit", "pushed 2 commits"),
    ];
    let node = one_page(&notes, &[]);
    let reply = move |_: &[MergeRequestIid], _: Option<&str>, _: Option<&str>| {
        Ok(answer(std::slice::from_ref(&node)))
    };

    let (call, _) = answered_by(&[1], SAM, &reply);

    let commits = Activity::Commits {
        count: 1,
        titles: vec!["Fix".to_owned()],
    };
    let rows = [RowActivity {
        iid: MergeRequestIid(1),
        answer: ActivityAnswer::Read {
            entries: vec![entry(2, commits)],
        },
    }];
    assert_eq!(call.read.rows, rows);
    assert_eq!(call.unreadable, 2);
    let score = Complexity {
        score: 58,
        limit: 250,
    };
    assert_eq!(call.complexity, Some(score));
}

#[test]
fn the_batch_is_the_first_distinct_iids() {
    let mut asked = vec![5, 3, 5];
    asked.extend(100..130);

    let unread = unread_activity(&iids(&asked), "no project");

    let mut expected = vec![5, 3];
    expected.extend(100..108);
    let unread_iids: Vec<MergeRequestIid> = unread.iter().map(|row| row.iid).collect();
    assert_eq!(unread_iids, iids(&expected));
    assert!(unread.iter().all(|row| row.answer == failed("no project")));
    assert_eq!(first_distinct(&iids(&[2, 2, 2]), 3), iids(&[2]));
    assert_eq!(first_distinct(&iids(&[1, 2, 3]), 2), iids(&[1, 2]));
}
