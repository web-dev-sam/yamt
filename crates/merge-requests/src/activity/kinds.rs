use super::Activity;
use super::commits::commits_of;

/// `systemNoteMetadata.action` of a pushed commit's note.
pub(crate) const COMMIT_ACTION: &str = "commit";
/// GitLab's `READY_NOTE` (`app/services/system_notes/merge_requests_service.rb`), the whole body of a `title` note.
const MARKED_READY: &str = "marked this merge request as **ready**";
/// The start of `handle_merge_request_draft`'s body (`merge_requests_service.rb`), also `… **draft** from <commit>`.
const MARKED_DRAFT: &str = "marked this merge request as **draft**";

/// What a person's system note says they did, by GitLab's `action` and, for a title, its text; `None` for a kind
/// not shown (`discussion` "resolved all threads", `outdated`, `cross_reference`, …), no action, or a commit note
/// whose first line does not read as one.
pub(crate) fn system_activity(action: Option<&str>, body: &str) -> Option<Activity> {
    match action? {
        COMMIT_ACTION => commits_of(body),
        "approved" => Some(Activity::Approved),
        "unapproved" => Some(Activity::Unapproved),
        "requested_changes" => Some(Activity::RequestedChanges),
        "title" => Some(title_activity(body)),
        "description" => Some(Activity::EditedDescription),
        "reviewer" => Some(Activity::Reviewers {
            text: body.to_owned(),
        }),
        "assignee" => Some(Activity::Assignees {
            text: body.to_owned(),
        }),
        _ => None,
    }
}

/// GitLab writes ready, draft and a changed title under one action; only the text tells them apart.
fn title_activity(body: &str) -> Activity {
    if body == MARKED_READY {
        Activity::MarkedReady
    } else if body.starts_with(MARKED_DRAFT) {
        Activity::MarkedDraft
    } else {
        Activity::EditedTitle
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TITLE_CHANGE: &str = r#"<p>changed title from <code class="idiff"><span class="idiff left deletion">Draft: </span>Scope Pages namespace lookups to the request path<span class="idiff right deletion"> [ci skip]</span></code> to <code class="idiff">Scope Pages namespace lookups to the request path</code></p>"#;

    #[test]
    fn ready_draft_and_title_edits_are_told_apart_by_their_text() {
        let title = |body| system_activity(Some("title"), body);

        assert_eq!(title(MARKED_READY), Some(Activity::MarkedReady));
        assert_eq!(title(MARKED_DRAFT), Some(Activity::MarkedDraft));
        let draft_from_commit = "marked this merge request as **draft** from 63bdd176";
        assert_eq!(title(draft_from_commit), Some(Activity::MarkedDraft));
        assert_eq!(title(TITLE_CHANGE), Some(Activity::EditedTitle));
        let ready_and_more = "marked this merge request as **ready** again";
        assert_eq!(title(ready_and_more), Some(Activity::EditedTitle));
    }

    #[test]
    fn each_kept_action_is_its_kind() {
        let kind = |action, body| system_activity(Some(action), body);

        assert_eq!(
            kind("approved", "approved this merge request"),
            Some(Activity::Approved)
        );
        assert_eq!(
            kind("unapproved", "unapproved this merge request"),
            Some(Activity::Unapproved)
        );
        assert_eq!(
            kind("requested_changes", "requested changes"),
            Some(Activity::RequestedChanges)
        );
        assert_eq!(
            kind("description", "changed the description"),
            Some(Activity::EditedDescription)
        );
        let reviewers = "requested review from @GitLabDuo and @duo-security-review-gitlab-org";
        let reviewers_kind = Activity::Reviewers {
            text: reviewers.to_owned(),
        };
        assert_eq!(kind("reviewer", reviewers), Some(reviewers_kind));
        let assignees_kind = Activity::Assignees {
            text: "assigned to @rfarber".to_owned(),
        };
        assert_eq!(
            kind("assignee", "assigned to @rfarber"),
            Some(assignees_kind)
        );
        let commits = Activity::Commits {
            count: 1,
            titles: vec!["Title".to_owned()],
        };
        let commit_body = "added 1 commit\n\n<ul><li>abc1234 - Title</li></ul>";
        assert_eq!(kind(COMMIT_ACTION, commit_body), Some(commits));
    }

    #[test]
    fn resolved_all_threads_is_dropped() {
        let dropped = [
            (Some("discussion"), "resolved all threads"),
            (
                Some("outdated"),
                "changed this line in version 2 of the diff",
            ),
            (Some("cross_reference"), "mentioned in issue #12"),
            (Some("duo_agent_started"), "started a Duo agent"),
            (Some("duo_agent_completed"), "Duo agent completed"),
            (Some("reviewed"), "left review comments"),
            (None, "approved this merge request"),
        ];
        for (action, body) in dropped {
            assert_eq!(system_activity(action, body), None, "{action:?}");
        }
    }
}
