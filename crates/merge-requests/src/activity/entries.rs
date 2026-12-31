use std::collections::BTreeMap;

use crate::project::Project;
use crate::{DiscussionPlace, MergeRequestIid, WebPage};

use super::answer::{
    DiscussionNode, LabelAction, LabelEventNode, NoteNode, PositionNode, UserName,
};
use super::kinds::{COMMIT_ACTION, system_activity};
use super::{Activity, ActivityEntry, CommentRole};

/// One person's entries on one merge request, the pages they link, and their commit notes yamt could not read.
#[derive(Default)]
pub(super) struct PersonEntries {
    pub entries: Vec<ActivityEntry>,
    /// Each entry's page once.
    pub pages: Vec<WebPage>,
    pub unreadable: u32,
}

/// Where a discussion is and the page of its first comment: its first non-system note's.
#[derive(Clone)]
struct Starter {
    place: DiscussionPlace,
    page: Option<WebPage>,
}

/// Labels the person changed at one second.
struct LabelGroup {
    at: String,
    added: Vec<String>,
    removed: Vec<String>,
}

/// What `username` did on merge request `iid`, from all its notes (oldest first) and label events: their comments
/// and the discussions they resolved, their system notes GitLab names a shown kind, their label events by second.
pub(super) fn person_entries(
    username: &str,
    iid: MergeRequestIid,
    project: &Project,
    notes: Vec<NoteNode>,
    label_events: Vec<LabelEventNode>,
) -> PersonEntries {
    let mut found = PersonEntries::default();
    let mut starters = BTreeMap::new();
    for note in notes {
        if note.system {
            system_entry(username, note, &mut found);
        } else {
            comment_entries(username, iid, project, note, &mut starters, &mut found);
        }
    }
    found.entries.extend(label_entries(username, label_events));
    found
}

fn is_by(user: Option<&UserName>, username: &str) -> bool {
    user.is_some_and(|user| user.username == username)
}

fn system_entry(username: &str, note: NoteNode, found: &mut PersonEntries) {
    if !is_by(note.author.as_ref(), username) {
        return;
    }
    let action = note
        .system_note_metadata
        .and_then(|metadata| metadata.action);
    match system_activity(action.as_deref(), &note.body) {
        Some(what) => found.entries.push(ActivityEntry {
            at: note.created_at,
            what,
        }),
        None if action.as_deref() == Some(COMMIT_ACTION) => found.unreadable += 1,
        None => {}
    }
}

/// The person's comment, when `note` is theirs, and their resolve of its discussion, when `note` starts it.
/// `starters` holds each discussion seen so far: a note of a discussion not in it starts that discussion.
fn comment_entries(
    username: &str,
    iid: MergeRequestIid,
    project: &Project,
    note: NoteNode,
    starters: &mut BTreeMap<String, Starter>,
    found: &mut PersonEntries,
) {
    let page = note_page(project, iid, note.url.as_deref());
    let seen = note
        .discussion
        .as_ref()
        .and_then(|discussion| starters.get(&discussion.id));
    let (role, starter) = if let Some(starter) = seen {
        (CommentRole::Replied, starter.clone())
    } else {
        let starter = Starter {
            place: place_of(note.position),
            page: page.clone(),
        };
        if let Some(discussion) = &note.discussion {
            starters.insert(discussion.id.clone(), starter.clone());
            resolved_entry(username, discussion, &starter, found);
        }
        (CommentRole::Started, starter)
    };
    if !is_by(note.author.as_ref(), username) {
        return;
    }
    found.offer(page.clone());
    let what = Activity::Comment {
        role,
        place: starter.place,
        text: note.body,
        page,
    };
    found.entries.push(ActivityEntry {
        at: note.created_at,
        what,
    });
}

/// One `Resolved` when the person resolved `discussion`; GitLab sends it on each of its notes, so it is read from the
/// first only.
fn resolved_entry(
    username: &str,
    discussion: &DiscussionNode,
    starter: &Starter,
    found: &mut PersonEntries,
) {
    let Some(at) = &discussion.resolved_at else {
        return;
    };
    if !is_by(discussion.resolved_by.as_ref(), username) {
        return;
    }
    found.offer(starter.page.clone());
    let what = Activity::Resolved {
        place: starter.place.clone(),
        page: starter.page.clone(),
    };
    found.entries.push(ActivityEntry {
        at: at.clone(),
        what,
    });
}

/// The person's label events, one `Labels` per second, in GitLab's order; a deleted label is skipped.
fn label_entries(username: &str, label_events: Vec<LabelEventNode>) -> Vec<ActivityEntry> {
    let mut groups: Vec<LabelGroup> = Vec::new();
    for event in label_events {
        if !is_by(event.user.as_ref(), username) {
            continue;
        }
        let Some(label) = event.label else {
            continue;
        };
        if let Some(group) = groups.iter_mut().find(|group| group.at == event.created_at) {
            group.add(event.action, label.title);
        } else {
            let mut group = LabelGroup {
                at: event.created_at,
                added: Vec::new(),
                removed: Vec::new(),
            };
            group.add(event.action, label.title);
            groups.push(group);
        }
    }
    groups.into_iter().map(LabelGroup::entry).collect()
}

impl LabelGroup {
    fn add(&mut self, action: LabelAction, title: String) {
        match action {
            LabelAction::Add => self.added.push(title),
            LabelAction::Remove => self.removed.push(title),
        }
    }

    fn entry(self) -> ActivityEntry {
        ActivityEntry {
            at: self.at,
            what: Activity::Labels {
                added: self.added,
                removed: self.removed,
            },
        }
    }
}

impl PersonEntries {
    fn offer(&mut self, page: Option<WebPage>) {
        let Some(page) = page else {
            return;
        };
        if !self.pages.contains(&page) {
            self.pages.push(page);
        }
    }
}

/// As the discussions read places a discussion (`discussions/turn.rs` `place_of`): the new line, else the old.
fn place_of(position: Option<PositionNode>) -> DiscussionPlace {
    match position {
        None => DiscussionPlace::Overview,
        Some(position) => DiscussionPlace::File {
            path: position.file_path,
            line: position.new_line.or(position.old_line),
        },
    }
}

/// A note's page: GitLab's `url` only when it is the one GitLab builds for this note (`WebPage::note`).
fn note_page(project: &Project, iid: MergeRequestIid, url: Option<&str>) -> Option<WebPage> {
    WebPage::note(project.web_origin.as_deref()?, &project.web_path, iid, url?)
}
