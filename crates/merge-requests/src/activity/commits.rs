use dom_query::{Document, NodeRef};

use super::Activity;

/// GitLab's first line of a commit note, `added <N> commit` or `added <N> commits`
/// (`app/services/system_notes/commit_service.rb` `add_commits`).
const ADDED: &str = "added ";
const COMMIT: &str = "commit";
const COMMITS: &str = "commits";
const ID_TITLE_SEPARATOR: &str = " - ";
/// The shortest id GitLab writes: older GitLab wrote `short_id`, today's the full SHA (`commit_service.rb`).
const SHORTEST_ID: usize = 7;
const LONGEST_ID: usize = 40;
/// The summary `li` of one folded commit, `<sha> - 1 earlier commit` (`commit_service.rb` `truncated_new_commits`):
/// the only summary line with one id and no markup.
const ONE_EARLIER_COMMIT: &str = "1 earlier commit";

/// The commits a commit note's body tells: the count of its first line, and the title of each `li` that is one new
/// commit; `None` when the first line does not read so.
pub(crate) fn commits_of(body: &str) -> Option<Activity> {
    let count = added_count(body.lines().next()?)?;
    let document = Document::fragment(body);
    let mut titles = Vec::new();
    if let Some(items) = document.try_select("li") {
        for item in items.nodes() {
            if let Some(title) = commit_title(item) {
                titles.push(title);
            }
        }
    }
    Some(Activity::Commits { count, titles })
}

fn added_count(line: &str) -> Option<u32> {
    let (count, word) = line.strip_prefix(ADDED)?.split_once(' ')?;
    if word != COMMIT && word != COMMITS {
        return None;
    }
    count.parse().ok()
}

/// `<id> - <title>`, its title unescaped; `None` for a summary line: a range of ids, markup (the existing commits'
/// `from branch <code>…</code>`), or one folded commit.
fn commit_title(item: &NodeRef) -> Option<String> {
    if !item.element_children().is_empty() {
        return None;
    }
    let text = item.text();
    let (id, title) = text.split_once(ID_TITLE_SEPARATOR)?;
    let is_commit = is_commit_id(id) && title != ONE_EARLIER_COMMIT;
    is_commit.then(|| title.to_owned())
}

fn is_commit_id(id: &str) -> bool {
    (SHORTEST_ID..=LONGEST_ID).contains(&id.len()) && id.chars().all(|c| c.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE_COMMIT: &str = "added 1 commit\n\n<ul><li>d8c9751ce12f91e6f594feae2cac720976f12049 - Apply 1 \
        suggestion(s) to 1 file(s)</li></ul>\n\n[Compare with previous version](/gitlab-org/gitlab/-/merge_requests/\
        287739/diffs?diff_id=2312932420&start_sha=1464fc2f4c701f4a2b01f24bd180819413ba7f2e)";
    const TWO_COMMITS: &str = "added 2 commits\n\n<ul><li>63bdd1769427e58e683a943f9dedf7fef63a2c3a - fix: return \
        only matching group-site deployments for scoped lookups</li><li>d4b50ab5ba765e262ba20513e1a9009529afb5d6 - \
        fix: list only Pages-bearing children in child_names</li></ul>\n\n[Compare with previous version](…)";

    fn commits(count: u32, titles: &[&str]) -> Activity {
        let titles = titles.iter().map(|&title| title.to_owned()).collect();
        Activity::Commits { count, titles }
    }

    #[test]
    fn summary_lines_are_not_commits_and_titles_are_unescaped() {
        let folded = "added 15 commits\n\n<ul>\
            <li>1111111111111111111111111111111111111111...2222222222222222222222222222222222222222 - 2 commits from \
            branch <code>main</code></li>\
            <li>3333333333333333333333333333333333333333 - 1 commit from branch <code>main</code></li>\
            <li>4444444444444444444444444444444444444444..5555555555555555555555555555555555555555 - 2 earlier \
            commits</li>\
            <li>6666666666666666666666666666666666666666 - 1 earlier commit</li>\
            <li>abc1234 - Sort cards &amp; lists by due date</li>\
            <li>abc123 - six digits are no id</li>\
            <li>abcdefg - g is no hex digit</li>\
            <li>7777777777777777777777777777777777777777 - Escape &lt;b&gt; in titles</li></ul>";

        assert_eq!(
            commits_of(ONE_COMMIT),
            Some(commits(1, &["Apply 1 suggestion(s) to 1 file(s)"]))
        );
        let two = [
            "fix: return only matching group-site deployments for scoped lookups",
            "fix: list only Pages-bearing children in child_names",
        ];
        assert_eq!(commits_of(TWO_COMMITS), Some(commits(2, &two)));
        let listed = ["Sort cards & lists by due date", "Escape <b> in titles"];
        assert_eq!(commits_of(folded), Some(commits(15, &listed)));
    }

    #[test]
    fn an_unreadable_commit_line_drops_the_note() {
        let unreadable = [
            "added a commit\n\n<ul><li>abc1234 - Title</li></ul>",
            "added 2 changes\n\n<ul><li>abc1234 - Title</li></ul>",
            "pushed 1 commit\n\n<ul><li>abc1234 - Title</li></ul>",
            "added 1 commit and more",
            "",
        ];
        for body in unreadable {
            assert_eq!(commits_of(body), None, "{body:?}");
        }
        assert_eq!(commits_of("added 3 commits"), Some(commits(3, &[])));
    }
}
