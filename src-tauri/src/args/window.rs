use std::path::PathBuf;

use yamt_merge_requests::MergeRequestIid;
use yamt_range::RangeSpec;

use super::{
    Ai, Invocation, MERGE_REQUEST_NAMES_ITSELF, REVIEW_OF_WITHOUT_RANGE, RangeOf, START_FOLDER,
    StartScreen,
};

pub(super) const DIFF_WITH_REPO: &str = "--diff compares pasted text and takes no --repo";
pub(super) const DIFF_TWICE: &str =
    "give --diff, one --diff=<range> or one merge request (--diff=!<iid> or --mr=<iid>), not more";
pub(super) const RANGE_FLAG: &str = "--diff=";
pub(super) const MERGE_REQUEST_FLAG: &str = "--mr=";
const MERGE_REQUEST_MARK: char = '!';
const RANGE_DOTS: &str = "..";

/// What the `--diff` and `--mr=` flags seen so far ask for.
pub(super) enum Window {
    Merge,
    Compare,
    Range(RangeSpec),
    MergeRequest(MergeRequestIid),
}

impl Window {
    pub(super) fn with_compare(self) -> Result<Window, String> {
        match self {
            Window::Merge | Window::Compare => Ok(Window::Compare),
            Window::Range(_) | Window::MergeRequest(_) => Err(DIFF_TWICE.to_owned()),
        }
    }

    /// `--diff=<text>`: a merge request when `text` starts with `!` and holds no `..`, else a range.
    pub(super) fn with_range(self, text: &str) -> Result<Window, String> {
        match self {
            Window::Merge => match text.strip_prefix(MERGE_REQUEST_MARK) {
                Some(number) if !text.contains(RANGE_DOTS) => merge_request_number(number)
                    .map(Window::MergeRequest)
                    .ok_or_else(|| {
                        format!(
                            "{RANGE_FLAG}!{number}: give a merge request number, such as --diff=!12"
                        )
                    }),
                Some(_) | None => RangeSpec::parse(text)
                    .map(Window::Range)
                    .map_err(|error| error.to_string()),
            },
            Window::Compare | Window::Range(_) | Window::MergeRequest(_) => {
                Err(DIFF_TWICE.to_owned())
            }
        }
    }

    /// `--mr=<number>`: `--diff=!<number>` without the quotes an interactive shell needs.
    pub(super) fn with_merge_request(self, number: &str) -> Result<Window, String> {
        match self {
            Window::Merge => merge_request_number(number)
                .map(Window::MergeRequest)
                .ok_or_else(|| {
                    format!(
                        "{MERGE_REQUEST_FLAG}{number}: give a merge request number, such as --mr=12"
                    )
                }),
            Window::Compare | Window::Range(_) | Window::MergeRequest(_) => {
                Err(DIFF_TWICE.to_owned())
            }
        }
    }

    pub(super) fn started_on(self, start: StartScreen) -> Window {
        match (self, start) {
            (Window::Merge, StartScreen::MergeRequests) => Window::Compare,
            (window, StartScreen::Files | StartScreen::MergeRequests) => window,
        }
    }
}

/// A merge request's number as `--review-of`, `--diff=!` and `--mr=` take it: a `u32` above 0.
pub(super) fn merge_request_number(text: &str) -> Option<MergeRequestIid> {
    let iid = text.parse::<u32>().ok()?;
    (iid > 0).then_some(MergeRequestIid(iid))
}

pub(super) fn invocation(
    window: Window,
    repo: Option<PathBuf>,
    range_of: RangeOf,
    ai: Ai,
    start: StartScreen,
) -> Result<Invocation, String> {
    let repo_or_start = |repo: Option<PathBuf>| repo.unwrap_or_else(|| PathBuf::from(START_FOLDER));
    match (window, repo, range_of) {
        (Window::Compare | Window::Merge, _, RangeOf::MergeRequest { .. }) => {
            Err(REVIEW_OF_WITHOUT_RANGE.to_owned())
        }
        (Window::MergeRequest(_), _, RangeOf::MergeRequest { .. }) => {
            Err(MERGE_REQUEST_NAMES_ITSELF.to_owned())
        }
        (Window::Compare, Some(_), RangeOf::SideNames) => Err(DIFF_WITH_REPO.to_owned()),
        (Window::Compare, None, RangeOf::SideNames) => Ok(Invocation::Compare { ai, start }),
        (Window::Range(spec), repo, range_of) => Ok(Invocation::Range {
            spec,
            repo: repo_or_start(repo),
            ai,
            start,
            range_of,
        }),
        (Window::MergeRequest(iid), repo, RangeOf::SideNames) => Ok(Invocation::MergeRequest {
            iid,
            repo: repo_or_start(repo),
            ai,
            start,
        }),
        (Window::Merge, repo, RangeOf::SideNames) => Ok(Invocation::Merge {
            repo: repo_or_start(repo),
        }),
    }
}
