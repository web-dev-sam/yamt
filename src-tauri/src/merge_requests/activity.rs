use yamt_merge_requests::{Glab, MergeRequestIid, RowActivity, read_activity, unread_activity};

use super::{MergeRequestState, NO_PROJECT, offer};

/// No GitLab project → each asked row fails; else glab reads `username`'s activity on them, and every entry's page
/// is offered before the rows are returned. Never holds `pages` while glab runs.
pub(super) fn activity_reply(
    state: &MergeRequestState,
    glab: Option<&Glab>,
    username: &str,
    iids: &[MergeRequestIid],
) -> Vec<RowActivity> {
    let Ok(repository) = &state.gitlab else {
        return unread_activity(iids, NO_PROJECT);
    };
    let read = read_activity(repository, glab, username, iids);
    offer(state, read.pages, Vec::new());
    read.rows
}
