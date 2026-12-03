use std::path::Path;

use yamt_merge_requests::{GitLabRepository, MergeRequestIid, OpenReply, gitlab_repository};

use crate::range::without_controls;

/// The GitLab repository holding `folder`, for the terminal's `--diff=!<iid>`.
pub(crate) fn gitlab_repository_in(folder: &Path) -> Result<GitLabRepository, String> {
    gitlab_repository(folder).ok_or_else(|| {
        format!(
            "{} is not in a git repository with a remote on a GitLab server",
            folder.display()
        )
    })
}

/// The terminal's one line for `reply` about merge request `iid`: the window's words stay in the page.
pub(crate) fn refusal_line(reply: &OpenReply, iid: MergeRequestIid) -> String {
    let iid = iid.0;
    let line = match reply {
        OpenReply::AlreadyOpen => format!("!{iid} is already open in another yamt window."),
        OpenReply::Preparing => {
            format!("GitLab is still preparing the changes of !{iid}; try again in a moment.")
        }
        OpenReply::NotOpen => {
            format!("!{iid} is not an open merge request of this repository's GitLab project.")
        }
        OpenReply::NoRemote { project } => format!(
            "No remote of this repository points to {project}, so !{iid} cannot be fetched."
        ),
        OpenReply::FetchFailed { message } => format!("Could not fetch !{iid}: {message}"),
        OpenReply::MissingCommit { short_id } => {
            format!("Commit {short_id} of !{iid} is not in the repository, even after fetching.")
        }
        OpenReply::StartFailed { message } => {
            format!("Could not start a window for !{iid}: {message}")
        }
        OpenReply::Opened => format!("!{iid} opened in a new window."),
        OpenReply::GlabMissing => "glab is not installed (not found on PATH)".to_owned(),
        OpenReply::NotLoggedIn { detail } => format!("glab is not logged in: {detail}"),
        OpenReply::Failed { message } => format!("glab failed: {message}"),
    };
    without_controls(&line)
}

#[cfg(test)]
pub(crate) mod tests;
