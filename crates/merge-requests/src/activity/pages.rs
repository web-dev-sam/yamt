use crate::MergeRequestIid;
use crate::page::Connection;

use super::answer::{LabelEventNode, MergeRequestNode, NoteNode, parsed};
use super::{ACTIVITY_PAGES, Fetch};

const TOO_MANY_NOTES: &str = "more than 1,000 notes";
const NO_CURSOR: &str =
    "GitLab says more notes or label events follow, but sent no cursor for them";

/// Every note and label event of one merge request, oldest note first.
pub(super) struct Gathered {
    pub notes: Vec<NoteNode>,
    pub label_events: Vec<LabelEventNode>,
}

/// The discussions read's words for a merge request GitLab's answer leaves out.
pub(super) fn not_sent(iid: MergeRequestIid) -> String {
    format!("GitLab sent no merge request !{}", iid.0)
}

/// `first` and each later page of merge request `iid`'s notes and label events, at most `ACTIVITY_PAGES` queries.
/// A later page is asked with the cursor of each connection still unfinished; a finished connection's answer starts
/// over without a cursor, so it is not read again.
pub(super) fn every_page(
    iid: MergeRequestIid,
    first: MergeRequestNode,
    fetch: &mut Fetch,
) -> Result<Gathered, String> {
    let mut notes = Vec::new();
    let mut label_events = Vec::new();
    let mut notes_after = read_page(first.notes, &mut notes)?;
    let mut labels_after = read_labels(first.resource_label_events, &mut label_events)?;
    let mut pages = 1;
    while notes_after.is_some() || labels_after.is_some() {
        if pages == ACTIVITY_PAGES {
            return Err(TOO_MANY_NOTES.to_owned());
        }
        let later =
            merge_request_page(iid, notes_after.as_deref(), labels_after.as_deref(), fetch)?;
        pages += 1;
        if notes_after.is_some() {
            notes_after = read_page(later.notes, &mut notes)?;
        }
        if labels_after.is_some() {
            labels_after = read_labels(later.resource_label_events, &mut label_events)?;
        }
    }
    Ok(Gathered {
        notes,
        label_events,
    })
}

/// Merge request `iid` as the activity query for `[iid]` answers it, after the cursors given.
fn merge_request_page(
    iid: MergeRequestIid,
    notes_after: Option<&str>,
    labels_after: Option<&str>,
    fetch: &mut Fetch,
) -> Result<MergeRequestNode, String> {
    let mut batch = fetch(&[iid], notes_after, labels_after).and_then(|json| parsed(&json))?;
    batch
        .merge_requests
        .remove(&iid)
        .ok_or_else(|| not_sent(iid))
}

/// Adds `page`'s nodes to `read`; the cursor of the page after it, `None` after the last.
fn read_page<T>(page: Connection<T>, read: &mut Vec<T>) -> Result<Option<String>, String> {
    read.extend(page.nodes);
    match (page.page_info.has_next_page, page.page_info.end_cursor) {
        (false, _) => Ok(None),
        (true, Some(cursor)) => Ok(Some(cursor)),
        (true, None) => Err(NO_CURSOR.to_owned()),
    }
}

/// `read_page` for label events, which GitLab may send as null: then none, and none follow.
fn read_labels(
    page: Option<Connection<LabelEventNode>>,
    read: &mut Vec<LabelEventNode>,
) -> Result<Option<String>, String> {
    page.map_or(Ok(None), |page| read_page(page, read))
}
