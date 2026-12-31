use tauri::{Manager, Runtime, WebviewWindow};
use yamt_merge_requests::{Glab, MergeRequestIid, RowActivity, unread_activity};

use super::{MergeRequestState, NO_PROJECT, offer};
use crate::ipc_error::{IpcError, blocking_reply};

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
    let read = yamt_merge_requests::read_activity(repository, glab, username, iids);
    offer(state, read.pages, Vec::new());
    read.rows
}

#[tauri::command]
#[specta::specta]
pub(crate) async fn read_activity<R: Runtime>(
    window: WebviewWindow<R>,
    username: String,
    iids: Vec<MergeRequestIid>,
) -> Result<Vec<RowActivity>, IpcError> {
    blocking_reply(move || {
        Ok(activity_reply(
            &window.state(),
            Glab::find().as_ref(),
            &username,
            &iids,
        ))
    })
    .await
}
