use serde_json::json;

use crate::discussions::{DISCUSSIONS_PER_PAGE, NOTES_READ};
use crate::links::lookup::Part;
use crate::links::target::Namespace;
use crate::{MAX_FAILED_JOBS, MergeRequestIid, PAGE_SIZE, PeopleAction, PeopleChange, PeopleGroup};

pub(crate) use rest::{
    draft_notes_args, draft_reply_args, draft_reply_body, markdown_args, markdown_body, reply_args,
    reply_body, resolve_args, resolve_body, submit_review_args, submit_review_body,
};

mod rest;

/// A merge request's state, title, branches, source project and the two commits of its diff, asked afresh on each
/// open so a push since the list loaded counts.
const DETAILS_QUERY: &str = "query MergeRequestDetails($fullPath: ID!, $iid: String!) { \
     project(fullPath: $fullPath) { mergeRequest(iid: $iid) { \
     state title sourceBranch targetBranch sourceProjectId targetProjectId \
     sourceProject { namespace { fullPath } } diffRefs { baseSha headSha } } } }";

/// What resolving a merge request's conflicts needs, asked afresh on each click: its state, its two branches and
/// whether the source branch lives in the target's project.
const BRANCHES_QUERY: &str = "query MergeRequestBranches($fullPath: ID!, $iid: String!) { \
     project(fullPath: $fullPath) { mergeRequest(iid: $iid) { \
     state sourceBranch targetBranch sourceProjectId targetProjectId } } }";

/// A merge request's state and reviewers, asked afresh before a review is asked for again: who is still a reviewer,
/// their global id and how far their review is.
const REVIEWERS_QUERY: &str = "query MergeRequestReviewers($fullPath: ID!, $iid: String!) { \
     project(fullPath: $fullPath) { mergeRequest(iid: $iid) { \
     state reviewers { nodes { id username name avatarUrl \
     mergeRequestInteraction { approved reviewState } } } } } }";

/// Asks a reviewer for their review again (GitLab's "Re-request review"), answering the merge request's reviewers.
const REREQUEST_MUTATION: &str = "mutation RerequestReview($projectPath: ID!, $iid: String!, $userId: UserID!) { \
     mergeRequestReviewerRereview(input: { projectPath: $projectPath, iid: $iid, userId: $userId }) { \
     errors mergeRequest { reviewers { nodes { username name avatarUrl \
     mergeRequestInteraction { approved reviewState } } } } } }";

/// A merge request's description as GitLab renders it, asked afresh on every open of the panel: 10 of GitLab's limit
/// of 200 logged out on gitlab.com, measured 2026-11-04. The operation name routes the fake glab.
const DESCRIPTION_QUERY: &str = "query MergeRequestDescription($fullPath: ID!, $iid: String!) { \
     project(fullPath: $fullPath) { mergeRequest(iid: $iid) { descriptionHtml } } }";

/// `glab api graphql` reading the request's JSON body from stdin.
pub(crate) const GRAPHQL_BODY_ARGS: [&str; 4] = ["api", "graphql", "--input", "-"];

/// The project's people whose name, username or public email matches `$search`, as GitLab's own merge-request
/// dropdown asks (`project_autocomplete_users_with_mr_permissions.query.graphql`): at most 20, sorted by name; 13 of
/// GitLab's limit of 250 on gitlab-org/gitlab, measured on gitlab.com on 2026-11-03.
const PEOPLE_SEARCH_QUERY: &str = "query PeopleSearch($fullPath: ID!, $search: String!) { \
     project(fullPath: $fullPath) { autocompleteUsers(search: $search) { username name avatarUrl } } }";

/// Adds or removes assignees by username against GitLab's list at that moment, answering both of the merge
/// request's lists with the list query's fields.
const SET_ASSIGNEES_MUTATION: &str = "mutation SetAssignees($projectPath: ID!, $iid: String!, \
     $usernames: [String!]!, $mode: MutationOperationMode!) { changed: mergeRequestSetAssignees(input: { \
     projectPath: $projectPath, iid: $iid, assigneeUsernames: $usernames, operationMode: $mode }) { errors \
     mergeRequest { assignees { nodes { username name avatarUrl } } \
     reviewers { nodes { username name avatarUrl mergeRequestInteraction { approved reviewState } } } } } }";

/// The same for reviewers.
const SET_REVIEWERS_MUTATION: &str = "mutation SetReviewers($projectPath: ID!, $iid: String!, \
     $usernames: [String!]!, $mode: MutationOperationMode!) { changed: mergeRequestSetReviewers(input: { \
     projectPath: $projectPath, iid: $iid, reviewerUsernames: $usernames, operationMode: $mode }) { errors \
     mergeRequest { assignees { nodes { username name avatarUrl } } \
     reviewers { nodes { username name avatarUrl mergeRequestInteraction { approved reviewState } } } } } }";

/// One page of the project's open merge requests, newest created first, each with its description (only whether it
/// holds more than white space reaches the window), its latest pipeline's failed jobs (the latest run of each), its
/// merge status and size, its people, labels and your permission to update it, its source branch's name to copy, and
/// its target branch and head commit for the local conflict check; 172 of GitLab's complexity limit of 250, measured
/// logged in on gitlab.com on 2026-11-04, before the one scalar field `sourceBranch` was added
/// (`docs/slices/briefs/mr-row-details-rust.md`; `.omp/run/notes/MrOverviewDesign.md` §2.2,
/// `docs/slices/briefs/mr-conflicts-design.md` §1, `docs/slices/briefs/local-conflicts-design.md` §1,
/// `docs/slices/briefs/mr-row-details-design.md` §1.1, `docs/slices/briefs/mr-description-design.md` §1.3). One line,
/// so the fake glab logs each call on one line.
fn list_query() -> String {
    format!(
        "query MergeRequestPage($fullPath: ID!, $first: Int!, $after: String) {{ \
         queryComplexity {{ score limit }} \
         currentUser {{ username }} \
         project(fullPath: $fullPath) {{ \
         mergeRequests(state: opened, sort: CREATED_DESC, first: $first, after: $after) {{ \
         pageInfo {{ hasNextPage endCursor }} \
         nodes {{ \
         iid title description createdAt draft \
         author {{ username name avatarUrl }} \
         labels {{ nodes {{ title color textColor }} }} \
         assignees {{ nodes {{ username name avatarUrl }} }} \
         reviewers {{ nodes {{ username name avatarUrl mergeRequestInteraction {{ approved reviewState }} }} }} \
         approvedBy {{ nodes {{ username name avatarUrl }} }} \
         userPermissions {{ updateMergeRequest }} \
         resolvableDiscussionsCount resolvedDiscussionsCount \
         detailedMergeStatus conflicts diffStats {{ additions deletions }} diffRefs {{ baseSha }} \
         sourceProjectId targetProjectId sourceBranch targetBranch diffHeadSha \
         headPipeline {{ status \
         jobs(statuses: [FAILED], retried: false, first: {MAX_FAILED_JOBS}) {{ \
         pageInfo {{ hasNextPage }} nodes {{ name allowFailure webPath stage {{ name }} }} }} }} \
         }} }} }} }}"
    )
}

/// `glab api graphql` for the page after `after`, the first page when `None`.
pub(crate) fn list_args(full_path: &str, after: Option<&str>) -> Vec<String> {
    let mut args = vec![
        "api".to_owned(),
        "graphql".to_owned(),
        "-f".to_owned(),
        format!("query={}", list_query()),
        "-f".to_owned(),
        format!("fullPath={full_path}"),
        "-F".to_owned(),
        format!("first={PAGE_SIZE}"),
    ];
    if let Some(cursor) = after {
        args.push("-f".to_owned());
        args.push(format!("after={cursor}"));
    }
    args
}

/// `glab api graphql` for merge request `iid`'s details.
pub(crate) fn details_args(full_path: &str, iid: MergeRequestIid) -> Vec<String> {
    merge_request_args(DETAILS_QUERY, full_path, iid)
}

/// `glab api graphql` for merge request `iid`'s branches.
pub(crate) fn branches_args(full_path: &str, iid: MergeRequestIid) -> Vec<String> {
    merge_request_args(BRANCHES_QUERY, full_path, iid)
}

/// `glab api graphql` for merge request `iid`'s state and reviewers.
pub(crate) fn reviewers_args(full_path: &str, iid: MergeRequestIid) -> Vec<String> {
    merge_request_args(REVIEWERS_QUERY, full_path, iid)
}

/// `glab api graphql` for merge request `iid`'s description as GitLab renders it.
pub(crate) fn description_args(full_path: &str, iid: MergeRequestIid) -> Vec<String> {
    merge_request_args(DESCRIPTION_QUERY, full_path, iid)
}

/// Every discussion of the merge requests `$iids` with every note, GitLab's rendering of each and what the thread
/// needs (edits, permissions), read by `read_discussions` and `read_discussion_thread`
/// (`docs/slices/briefs/mr-threads-design.md` §1.2, §1.3): 88 of GitLab's limit of 200 for 20 merge requests logged
/// out, measured; logged in, 64 of 250 for 10 busy merge requests of gitlab-org/gitlab in 23.5 s and 46 for one of
/// the playground's in 0.9 s, measured on gitlab.com on 2026-11-04. One line, so the fake glab logs each call on one
/// line.
fn discussions_query() -> String {
    format!(
        "query MergeRequestDiscussions($fullPath: ID!, $iids: [String!], $first: Int!, $discussionsAfter: String) {{ \
         queryComplexity {{ score limit }} \
         project(fullPath: $fullPath) {{ mergeRequests(iids: $iids, first: $first) {{ nodes {{ \
         iid discussionLocked userPermissions {{ createNote }} \
         discussions(first: {DISCUSSIONS_PER_PAGE}, after: $discussionsAfter) {{ \
         pageInfo {{ hasNextPage endCursor }} nodes {{ id resolvable resolved userPermissions {{ resolveNote }} \
         notes(first: {NOTES_READ}) {{ pageInfo {{ hasNextPage }} nodes {{ \
         system author {{ username name avatarUrl }} body bodyHtml createdAt lastEditedAt \
         lastEditedBy {{ username name avatarUrl }} url position {{ filePath newLine oldLine }} \
         }} }} }} }} }} }} }} }}"
    )
}

/// `glab api graphql` for the open discussions of `iids`, from the discussions after `after` when given.
pub(crate) fn discussions_args(
    full_path: &str,
    iids: &[MergeRequestIid],
    after: Option<&str>,
) -> Vec<String> {
    let mut args = merge_requests_args(&discussions_query(), full_path, iids);
    if let Some(cursor) = after {
        args.push("-f".to_owned());
        args.push(format!("discussionsAfter={cursor}"));
    }
    args
}

/// Every note (system notes included) and label event of the merge requests `$iids`, a page of each, as one
/// person's activity needs them (`docs/slices/briefs/mr-activity-design.md` §3.1): 109 of GitLab's limit of 250 for
/// the 10 busiest open merge requests of gitlab-org/gitlab logged in, measured on gitlab.com on 2026-12-31. One line,
/// so the fake glab logs each call on one line.
fn activity_query() -> String {
    format!(
        "query MergeRequestActivity($fullPath: ID!, $iids: [String!], $first: Int!, $notesAfter: String, \
         $labelsAfter: String) {{ queryComplexity {{ score limit }} \
         project(fullPath: $fullPath) {{ mergeRequests(iids: $iids, first: $first) {{ nodes {{ iid \
         notes(first: {DISCUSSIONS_PER_PAGE}, after: $notesAfter) {{ pageInfo {{ hasNextPage endCursor }} nodes {{ \
         system systemNoteMetadata {{ action }} author {{ username }} body createdAt url \
         position {{ filePath newLine oldLine }} discussion {{ id resolvedAt resolvedBy {{ username }} }} }} }} \
         resourceLabelEvents(first: {DISCUSSIONS_PER_PAGE}, after: $labelsAfter) {{ \
         pageInfo {{ hasNextPage endCursor }} nodes {{ \
         action createdAt user {{ username }} label {{ title }} }} }} }} }} }} }}"
    )
}

/// `glab api graphql` for the notes and label events of `iids`, from the notes after `notes_after` and the label
/// events after `labels_after`, each only when given.
pub(crate) fn activity_args(
    full_path: &str,
    iids: &[MergeRequestIid],
    notes_after: Option<&str>,
    labels_after: Option<&str>,
) -> Vec<String> {
    let mut args = merge_requests_args(&activity_query(), full_path, iids);
    if let Some(cursor) = notes_after {
        args.push("-f".to_owned());
        args.push(format!("notesAfter={cursor}"));
    }
    if let Some(cursor) = labels_after {
        args.push("-f".to_owned());
        args.push(format!("labelsAfter={cursor}"));
    }
    args
}

/// `glab api graphql` for `query` on the merge requests `iids`: `-F iids=<a JSON array of strings> -F first=<their
/// count>`.
fn merge_requests_args(query: &str, full_path: &str, iids: &[MergeRequestIid]) -> Vec<String> {
    let numbers: Vec<String> = iids.iter().map(|iid| iid.0.to_string()).collect();
    vec![
        "api".to_owned(),
        "graphql".to_owned(),
        "-f".to_owned(),
        format!("query={query}"),
        "-f".to_owned(),
        format!("fullPath={full_path}"),
        "-F".to_owned(),
        format!("iids={}", json!(numbers)),
        "-F".to_owned(),
        format!("first={}", iids.len()),
    ]
}

/// `glab api graphql` for the project's people matching `text`: `-f search=<text>`, a raw string glab never reads as
/// `@file` (measured with glab 1.126.0 on gitlab.com on 2026-11-03: `search=@sam` searched the text).
pub(crate) fn people_search_args(full_path: &str, text: &str) -> Vec<String> {
    vec![
        "api".to_owned(),
        "graphql".to_owned(),
        "-f".to_owned(),
        format!("query={PEOPLE_SEARCH_QUERY}"),
        "-f".to_owned(),
        format!("fullPath={full_path}"),
        "-f".to_owned(),
        format!("search={text}"),
    ]
}

/// What the links lookup asks of each work item: fields every GitLab edition has at 15.6, `Group.workItems` at 16.3
/// (`docs/slices/briefs/mr-links-design.md` §1.2, RK69); the hierarchy widget's parent, never `Issue.epic`.
const LINKED_FRAGMENT: &str = "fragment linked on WorkItem { iid title state webUrl workItemType { name } \
     widgets { ... on WorkItemWidgetHierarchy { parent { iid title webUrl workItemType { name } } } } }";

/// The alias of the call's `k`-th part, from 0.
pub(crate) fn part_name(k: usize) -> String {
    format!("part{k}")
}

/// The titles, states and direct parents of the work items `$iids<k>` of each project or group `$path<k>`: 50 of
/// GitLab's limit of 250 for 3 iids of a project and 2 of a group, 124 for 100 iids of a project, measured logged in
/// on gitlab.com on 2026-11-04. One line, so the fake glab logs each call on one line.
fn links_query(call: &[Part]) -> String {
    let mut variables = Vec::new();
    let mut parts = Vec::new();
    for (k, part) in call.iter().enumerate() {
        variables.push(format!(
            "$path{k}: ID!, $iids{k}: [String!], $first{k}: Int!"
        ));
        let owner = match part.namespace {
            Namespace::Project(_) => "project",
            Namespace::Group(_) => "group",
        };
        parts.push(format!(
            "{}: {owner}(fullPath: $path{k}) {{ workItems(iids: $iids{k}, first: $first{k}) {{ nodes {{ ...linked }} }} }}",
            part_name(k)
        ));
    }
    format!(
        "query MergeRequestLinks({}) {{ queryComplexity {{ score limit }} {} }} {LINKED_FRAGMENT}",
        variables.join(", "),
        parts.join(" ")
    )
}

/// `glab api graphql` for one call of the links lookup: `-f query=<the query> -f path<k>=<full path> -F
/// iids<k>=<a JSON array of strings> -F first<k>=<their count>` for each part.
pub(crate) fn links_args(call: &[Part]) -> Vec<String> {
    let mut args = vec![
        "api".to_owned(),
        "graphql".to_owned(),
        "-f".to_owned(),
        format!("query={}", links_query(call)),
    ];
    for (k, part) in call.iter().enumerate() {
        let iids: Vec<String> = part.iids.iter().map(u64::to_string).collect();
        args.extend([
            "-f".to_owned(),
            format!("path{k}={}", part.namespace.path()),
            "-F".to_owned(),
            format!("iids{k}={}", json!(iids)),
            "-F".to_owned(),
            format!("first{k}={}", part.iids.len()),
        ]);
    }
    args
}

/// The JSON body asking the reviewer with global id `user_id` (`gid://gitlab/User/<n>`) for their review of merge
/// request `iid` again; the id travels as a variable, never inside the query text.
pub(crate) fn rerequest_body(full_path: &str, iid: MergeRequestIid, user_id: &str) -> Vec<u8> {
    let body = json!({
        "query": REREQUEST_MUTATION,
        "variables": { "projectPath": full_path, "iid": iid.0.to_string(), "userId": user_id },
    });
    body.to_string().into_bytes()
}

/// The JSON body asking for `change` on merge request `iid`: the group's mutation, one username, `APPEND` or
/// `REMOVE`; the username travels as a variable, never inside the query text.
pub(crate) fn people_change_body(
    full_path: &str,
    iid: MergeRequestIid,
    change: &PeopleChange,
) -> Vec<u8> {
    let mutation = match change.group {
        PeopleGroup::Assignees => SET_ASSIGNEES_MUTATION,
        PeopleGroup::Reviewers => SET_REVIEWERS_MUTATION,
    };
    let mode = match change.action {
        PeopleAction::Add => "APPEND",
        PeopleAction::Remove => "REMOVE",
    };
    let body = json!({
        "query": mutation,
        "variables": {
            "projectPath": full_path,
            "iid": iid.0.to_string(),
            "usernames": [change.username],
            "mode": mode,
        },
    });
    body.to_string().into_bytes()
}

fn merge_request_args(query: &str, full_path: &str, iid: MergeRequestIid) -> Vec<String> {
    vec![
        "api".to_owned(),
        "graphql".to_owned(),
        "-f".to_owned(),
        format!("query={query}"),
        "-f".to_owned(),
        format!("fullPath={full_path}"),
        "-f".to_owned(),
        format!("iid={}", iid.0),
    ]
}

#[cfg(test)]
mod tests;
