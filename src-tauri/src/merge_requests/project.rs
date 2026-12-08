/// What the window is told at start about its GitLab project (plan §2 #210).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, specta::Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub(crate) enum GitLabProject {
    /// No project; `why` is what the window says when it was asked to open its merge-request page.
    None { why: NoProject },
    /// A repository with a remote on a GitLab server; `repository` = the absolute common git dir, the filters' key.
    Found { repository: String },
}

/// Why a window has no GitLab project.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, specta::Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub(crate) enum NoProject {
    /// A launcher start before any window opened a project (or the last-project file unreadable: logged).
    NotRemembered,
    /// The remembered root is no longer a folder.
    FolderGone { folder: String },
    /// `folder` (absolute, lossy UTF-8) is not in a git repository with a remote on a GitLab server.
    NotOnGitLab { folder: String },
}
