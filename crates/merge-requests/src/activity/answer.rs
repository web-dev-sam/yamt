use std::collections::BTreeMap;

use serde::Deserialize;

use crate::MergeRequestIid;
use crate::page::{Complexity, Connection, NO_PROJECT, Nodes, graphql_data, merge_request_iid};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Data {
    query_complexity: Option<Complexity>,
    project: Option<ProjectNode>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProjectNode {
    merge_requests: Option<Nodes<MergeRequestNode>>,
}

/// A merge request as the activity query asks for it: a page of its notes and a page of its label events.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MergeRequestNode {
    iid: String,
    pub notes: Connection<NoteNode>,
    /// GitLab's schema lets it be null.
    pub resource_label_events: Option<Connection<LabelEventNode>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct NoteNode {
    pub system: bool,
    pub system_note_metadata: Option<SystemNoteMetadata>,
    pub author: Option<UserName>,
    pub body: String,
    pub created_at: String,
    pub url: Option<String>,
    pub position: Option<PositionNode>,
    pub discussion: Option<DiscussionNode>,
}

#[derive(Deserialize)]
pub(crate) struct SystemNoteMetadata {
    pub action: Option<String>,
}

#[derive(Deserialize)]
pub(crate) struct UserName {
    pub username: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PositionNode {
    pub file_path: String,
    pub new_line: Option<u32>,
    pub old_line: Option<u32>,
}

/// The discussion a note is in, as every note of it carries it.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DiscussionNode {
    pub id: String,
    pub resolved_at: Option<String>,
    pub resolved_by: Option<UserName>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LabelEventNode {
    pub action: LabelAction,
    pub created_at: String,
    pub user: Option<UserName>,
    /// `None` for a label deleted since.
    pub label: Option<LabelTitle>,
}

/// GitLab's `ResourceLabelEventAction`.
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum LabelAction {
    Add,
    Remove,
}

#[derive(Deserialize)]
pub(crate) struct LabelTitle {
    pub title: String,
}

/// One GraphQL answer of the activity query: each merge request by iid.
pub(crate) struct Batch {
    pub complexity: Option<Complexity>,
    pub merge_requests: BTreeMap<MergeRequestIid, MergeRequestNode>,
}

/// `Err` holds GitLab's first error, or what yamt could not read.
pub(crate) fn parsed(json: &[u8]) -> Result<Batch, String> {
    let data: Data = graphql_data(json)?;
    let nodes = data
        .project
        .and_then(|found| found.merge_requests)
        .ok_or(NO_PROJECT)?
        .nodes;
    let mut merge_requests = BTreeMap::new();
    for node in nodes {
        merge_requests.insert(merge_request_iid(&node.iid)?, node);
    }
    Ok(Batch {
        complexity: data.query_complexity,
        merge_requests,
    })
}
