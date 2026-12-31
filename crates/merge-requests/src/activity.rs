use serde::Serialize;
use specta::Type;
use yamt_gitio::Glab;

use crate::discussions::first_distinct;
use crate::page::Complexity;
use crate::project::{Project, ProjectRefusal};
use crate::query::activity_args;
use crate::{DiscussionPlace, GitLabRepository, MergeRequestIid, WebPage};

use answer::parsed;
use entries::{PersonEntries, person_entries};
use pages::{every_page, not_sent};

mod answer;
mod commits;
mod entries;
mod kinds;
mod pages;

/// Merge requests read in one glab call. Logged in on gitlab-org/gitlab (glab 1.141.0, 2026-12-31), the activity
/// query for the 10 open merge requests of design §1.3 took 7.7, 8.2 and 9.0 s (score 109 of 250, 749 kB; 6 of them
/// had a second notes page). Under 10 s, half of glab's deadline, so 10 (`docs/slices/briefs/mr-activity-rust.md`
/// step 1).
pub const ACTIVITY_BATCH: usize = 10;
/// The most activity queries per merge request; more fails that row.
pub(crate) const ACTIVITY_PAGES: u32 = 10;

/// One merge request's activity of one person, or why it was not read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RowActivity {
    /// The merge request.
    pub iid: MergeRequestIid,
    /// The person's entries on it, or why there are none to show.
    pub answer: ActivityAnswer,
}

/// How asking for a merge request's activity ended.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ActivityAnswer {
    /// Everything the person did on it that GitLab records, in no promised order.
    Read {
        /// The entries.
        entries: Vec<ActivityEntry>,
    },
    /// glab is not found on PATH.
    GlabMissing,
    /// `glab auth status` failed.
    NotLoggedIn {
        /// glab's first line, which names the instance.
        detail: String,
    },
    /// glab failed, timed out or answered something unexpected, in glab's or yamt's words.
    Failed {
        /// What went wrong.
        message: String,
    },
}

/// One thing the person did, and when.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ActivityEntry {
    /// When: GitLab's ISO 8601 time, as sent.
    pub at: String,
    /// What.
    pub what: Activity,
}

/// What the person did on a merge request.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Activity {
    /// Pushed commits (GitLab's "added N commits" note, written by the pusher).
    Commits {
        /// All commits the push added, as its first line counts them.
        count: u32,
        /// The titles of the new commits the note lists, at most GitLab's ten.
        titles: Vec<String>,
    },
    /// Wrote a comment, in any discussion.
    Comment {
        /// Whether it started its discussion.
        role: CommentRole,
        /// Where its discussion is.
        place: DiscussionPlace,
        /// Its raw body.
        text: String,
        /// Its page on GitLab; `None` when GitLab's `url` is not the one it builds for this note.
        page: Option<WebPage>,
    },
    /// Resolved a discussion (GitLab keeps who resolved it last; an unresolve is recorded nowhere).
    Resolved {
        /// Where the discussion is.
        place: DiscussionPlace,
        /// The page of its first comment.
        page: Option<WebPage>,
    },
    /// Approved the merge request.
    Approved,
    /// Revoked their approval.
    Unapproved,
    /// Requested changes.
    RequestedChanges,
    /// Marked the merge request as ready.
    MarkedReady,
    /// Marked the merge request as a draft.
    MarkedDraft,
    /// Changed the title.
    EditedTitle,
    /// Changed the description.
    EditedDescription,
    /// Changed the reviewers.
    Reviewers {
        /// GitLab's sentence, as sent ("requested review from @anna").
        text: String,
    },
    /// Changed the assignees.
    Assignees {
        /// GitLab's sentence, as sent ("assigned to @anna").
        text: String,
    },
    /// Added or removed labels at one second.
    Labels {
        /// The labels added, in GitLab's order.
        added: Vec<String>,
        /// The labels removed, in GitLab's order.
        removed: Vec<String>,
    },
}

/// Whether a comment started its discussion or answered in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum CommentRole {
    /// The first comment of its discussion.
    Started,
    /// A later comment, in anyone's discussion.
    Replied,
}

/// What the shell gets: the rows answered, and the pages it offers beside them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadActivity {
    /// One per merge request answered, in the asked order.
    pub rows: Vec<RowActivity>,
    /// Every entry's page, once each per row.
    pub pages: Vec<WebPage>,
}

/// Asks GitLab for the activity of `iids`, from the notes after the first cursor and the label events after the
/// second, each only when given.
pub(crate) type Fetch<'a> =
    dyn FnMut(&[MergeRequestIid], Option<&str>, Option<&str>) -> Result<Vec<u8>, String> + 'a;

/// One call's read and what its log line counts besides it.
struct Answered {
    read: ReadActivity,
    /// The activity queries run: the batch's and each later page's.
    queries: u32,
    /// GitLab's score of the batch's query; `None` when it sent none.
    complexity: Option<Complexity>,
    /// The person's commit notes whose first line did not read as one.
    unreadable: u32,
}

/// Answers the first `ACTIVITY_BATCH` distinct iids of `iids`, in their order, each once, with what `username` did
/// on it; nothing only for an empty `iids` (then no glab run). The batch is one glab call; a merge request with more
/// notes or label events than one page asks for its later pages alone. A failure of the login, the project or the
/// batch's call answers each row with it; a failure of one merge request's later pages answers that row alone.
#[must_use]
pub fn read_activity(
    repository: &GitLabRepository,
    glab: Option<&Glab>,
    username: &str,
    iids: &[MergeRequestIid],
) -> ReadActivity {
    let asked = first_distinct(iids, ACTIVITY_BATCH);
    let call = if asked.is_empty() {
        Answered::of(Vec::new())
    } else {
        through_glab(repository, glab, username, &asked)
    };
    log_read(&call);
    call.read
}

/// The same batch cut, each `Failed { message }`: for a window without a GitLab project.
#[must_use]
pub fn unread_activity(iids: &[MergeRequestIid], message: &str) -> Vec<RowActivity> {
    let failed = ActivityAnswer::Failed {
        message: message.to_owned(),
    };
    unanswered(&first_distinct(iids, ACTIVITY_BATCH), &failed)
        .read
        .rows
}

/// Each of `asked` answered `answer`, without a query.
fn unanswered(asked: &[MergeRequestIid], answer: &ActivityAnswer) -> Answered {
    let row = |&iid| RowActivity {
        iid,
        answer: answer.clone(),
    };
    Answered::of(asked.iter().map(row).collect())
}

fn through_glab(
    repository: &GitLabRepository,
    glab: Option<&Glab>,
    username: &str,
    asked: &[MergeRequestIid],
) -> Answered {
    let Some(glab) = glab else {
        return unanswered(asked, &ActivityAnswer::GlabMissing);
    };
    let project = match repository.logged_in_project(glab) {
        Ok(project) => project,
        Err(refused) => return unanswered(asked, &refused.into()),
    };
    let root = repository.root();
    let mut fetch =
        |iids: &[MergeRequestIid], notes_after: Option<&str>, labels_after: Option<&str>| {
            let args = activity_args(&project.full_path, iids, notes_after, labels_after);
            let args: Vec<&str> = args.iter().map(String::as_str).collect();
            glab.get(root, &args)
        };
    let batch_failed = |message| ActivityAnswer::from(repository.refusal(glab, message));
    answered(asked, &project, username, &mut fetch, &batch_failed)
}

/// Each asked row from the batch's answer and its later pages; a failing batch answers each row
/// `batch_failed(its words)`.
fn answered(
    asked: &[MergeRequestIid],
    project: &Project,
    username: &str,
    fetch: &mut Fetch,
    batch_failed: &dyn Fn(String) -> ActivityAnswer,
) -> Answered {
    let mut queries = 0;
    let mut counted =
        |iids: &[MergeRequestIid], notes_after: Option<&str>, labels_after: Option<&str>| {
            queries += 1;
            fetch(iids, notes_after, labels_after)
        };
    let first = match counted(asked, None, None).and_then(|json| parsed(&json)) {
        Ok(first) => first,
        Err(message) => {
            return Answered {
                queries,
                ..unanswered(asked, &batch_failed(message))
            };
        }
    };
    let mut found = first.merge_requests;
    let mut call = Answered {
        complexity: first.complexity,
        ..Answered::of(Vec::new())
    };
    for &iid in asked {
        let gathered = found
            .remove(&iid)
            .ok_or_else(|| not_sent(iid))
            .and_then(|node| every_page(iid, node, &mut counted));
        let answer = match gathered {
            Ok(gathered) => call.read_entries(person_entries(
                username,
                iid,
                project,
                gathered.notes,
                gathered.label_events,
            )),
            Err(message) => ActivityAnswer::Failed { message },
        };
        call.read.rows.push(RowActivity { iid, answer });
    }
    call.queries = queries;
    call
}

impl Answered {
    /// `rows`, before any query.
    fn of(rows: Vec<RowActivity>) -> Answered {
        Answered {
            read: ReadActivity {
                rows,
                pages: Vec::new(),
            },
            queries: 0,
            complexity: None,
            unreadable: 0,
        }
    }

    /// A row's answer from the person's entries; the call keeps their pages and counts their unreadable notes.
    fn read_entries(&mut self, person: PersonEntries) -> ActivityAnswer {
        self.unreadable += person.unreadable;
        self.read.pages.extend(person.pages);
        ActivityAnswer::Read {
            entries: person.entries,
        }
    }
}

/// Counts and GitLab's score only: never a name, a body or an address.
fn log_read(call: &Answered) {
    let rows = &call.read.rows;
    let counts = rows.iter().filter_map(|row| entry_count(&row.answer));
    let answered = counts.clone().count();
    let entries: usize = counts.sum();
    tracing::info!(
        asked = rows.len(),
        answered,
        failed = rows.len() - answered,
        entries,
        unreadable = call.unreadable,
        pages = call.read.pages.len(),
        queries = call.queries,
        score = call.complexity.map(|complexity| complexity.score),
        limit = call.complexity.map(|complexity| complexity.limit),
        "read one person's activity on merge requests"
    );
}

/// The entries of a row read; `None` for a row not read.
fn entry_count(answer: &ActivityAnswer) -> Option<usize> {
    match answer {
        ActivityAnswer::Read { entries } => Some(entries.len()),
        ActivityAnswer::GlabMissing
        | ActivityAnswer::NotLoggedIn { .. }
        | ActivityAnswer::Failed { .. } => None,
    }
}

impl From<ProjectRefusal> for ActivityAnswer {
    fn from(refused: ProjectRefusal) -> ActivityAnswer {
        match refused {
            ProjectRefusal::NotLoggedIn { detail } => ActivityAnswer::NotLoggedIn { detail },
            ProjectRefusal::Failed { message } => ActivityAnswer::Failed { message },
        }
    }
}

#[cfg(test)]
mod tests;
