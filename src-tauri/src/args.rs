use std::ffi::{OsStr, OsString};
use std::path::PathBuf;

use yamt_merge_requests::MergeRequestIid;
use yamt_range::{MergeRequestNames, RangeSpec};

use window::{MERGE_REQUEST_FLAG, RANGE_FLAG, Window, invocation, merge_request_number};

mod window;

pub(crate) const USAGE: &str = "\
usage: yamt [--repo <path>]
       yamt --mr
       yamt --diff [--mr]
       yamt --diff=<a>..<b> [--repo <path>] [--mr]
       yamt --diff=<a>...<b> [--repo <path>] [--mr]
       yamt '--diff=!<iid>' [--repo <path>] [--mr]
       yamt '--diff=!<iid>' --unreviewed [--repo <path>]
       yamt --mr=<iid> [--unreviewed] [--repo <path>]
       yamt --last-project

Resolves the conflicted files of the merge in progress in <path> (default: the current directory).
With --diff, compares any two pasted texts in two columns: no repository needed, its tabs kept between runs.
With --diff=<range>, shows read-only what changed between two commits of the repository: a..b compares the
two commits, a...b compares where b branched off a with b (a merge request's changes). Either side is any
name git knows (branch, tag, commit id, HEAD~3); an empty side is HEAD.
With --diff=!<iid>, opens merge request !<iid>'s changes as its merge-request page does: <iid> is its number in the
GitLab project of the repository's remote. Quote it: an interactive shell reads !<number> as a history line.
--mr=<iid> is the same without quotes.

  --repo <path>     any directory inside the work tree
  --diff            compare pasted texts instead of merging
  --diff=<range>    review a commit range
  --diff=!<iid>     a merge request's changes window
  --mr=<iid>        the same as --diff=!<iid>
  --unreviewed      with --diff=!<iid>: print the paths of its files not marked Reviewed, one per line, in the
                    list's order, and open no window
  --mr              open the merge-request page at start; without --diff=<range> it means --diff
  --last-project    open the merge-request page of the last repository a yamt window opened; the desktop's app
                    menu and the macOS Dock start yamt this way
  --review-of=<project>!<iid>  with --diff=<range>: remember Reviewed marks for this merge request
                    (the merge-request page passes it)
  --mr-title=<text> --mr-source=<branch> --mr-target=<branch>
                    with --review-of: the merge request's title and branches the window shows
                    (the merge-request page passes them)
  --help            print this help
  --version         print the version
";

const UNREVIEWED_WITHOUT_MERGE_REQUEST: &str = "--unreviewed goes with --diff=!<iid> or --mr=<iid>";
const MERGE_REQUEST_NAMES_ITSELF: &str = "--diff=!<iid> and --mr=<iid> find their merge request's marks and name \
     themselves: they take no --review-of, --mr-title, --mr-source or --mr-target";
const REVIEW_OF_FLAG: &str = "--review-of=";
const REVIEW_OF_WITHOUT_RANGE: &str = "--review-of goes with --diff=<range>";
const REVIEW_OF_TWICE: &str = "give one --review-of=<project>!<iid>";
const MR_TITLE_FLAG: &str = "--mr-title=";
const MR_SOURCE_FLAG: &str = "--mr-source=";
const MR_TARGET_FLAG: &str = "--mr-target=";
const MR_NAMES_APART: &str = "give --mr-title, --mr-source and --mr-target together, each once";
const MR_NAMES_WITHOUT_REVIEW_OF: &str =
    "--mr-title, --mr-source and --mr-target go with --review-of=<project>!<iid>";
const LAST_PROJECT_ALONE: &str = "give --last-project alone";
/// What macOS Launch Services adds when Gatekeeper opens an app: a process serial number, never a yamt argument.
const PROCESS_SERIAL_NUMBER: &str = "-psn_";
pub(crate) const LAST_PROJECT_FLAG: &str = "--last-project";
/// The folder yamt was started in: a merge's or range's repository unless `--repo` names one, and where the
/// compare window's merge-request page looks for a repository (plan §2 #94 as amended for #128–#135).
pub(crate) const START_FOLDER: &str = ".";

/// Who started yamt, as far as it can tell: Launch Services on macOS sets `YAMT_LAUNCHER` (the bundle's Info.plist
/// `LSEnvironment`); everything else — a terminal, git, an IDE task, a second window — is a command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StartedBy {
    Command,
    Launcher,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Invocation {
    Merge {
        repo: PathBuf,
    },
    Compare {
        start: StartScreen,
    },
    Range {
        spec: RangeSpec,
        repo: PathBuf,
        start: StartScreen,
        range_of: RangeOf,
    },
    /// `--diff=!<iid>`: merge request `iid`'s changes window, as its merge-request page opens it.
    MergeRequest {
        iid: MergeRequestIid,
        repo: PathBuf,
        start: StartScreen,
    },
    /// `--diff=!<iid> --unreviewed`: its files not marked Reviewed, printed; no window.
    Unreviewed {
        iid: MergeRequestIid,
        repo: PathBuf,
    },
    /// `--last-project`, or a launcher start without arguments: the last project's merge-request page (plan §2 #210).
    LastProject,
    Help,
    Version,
}

/// `--mr`: the compare or range window opens on its merge-request page instead of its files.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StartScreen {
    Files,
    MergeRequests,
}

/// What a range window is of: its two sides by name, or a merge request's changes (`--review-of`), which its Reviewed
/// marks and its heading follow (plan §2 #195, #199).
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum RangeOf {
    SideNames,
    MergeRequest {
        project: String,
        iid: u32,
        names: Option<MergeRequestNames>,
    },
}

impl RangeOf {
    fn with_review_of(self, text: &str) -> Result<RangeOf, String> {
        match self {
            RangeOf::SideNames => merge_request_of(text),
            RangeOf::MergeRequest { .. } => Err(REVIEW_OF_TWICE.to_owned()),
        }
    }

    fn named(self, names: MergeRequestNames) -> Result<RangeOf, String> {
        match self {
            RangeOf::MergeRequest { project, iid, .. } => Ok(RangeOf::MergeRequest {
                project,
                iid,
                names: Some(names),
            }),
            RangeOf::SideNames => Err(MR_NAMES_WITHOUT_REVIEW_OF.to_owned()),
        }
    }
}

impl Invocation {
    fn named(self, names: Option<MergeRequestNames>) -> Result<Invocation, String> {
        match (self, names) {
            (invocation, None) => Ok(invocation),
            (
                Invocation::Range {
                    spec,
                    repo,
                    start,
                    range_of,
                },
                Some(names),
            ) => Ok(Invocation::Range {
                spec,
                repo,
                start,
                range_of: range_of.named(names)?,
            }),
            (
                Invocation::Merge { .. }
                | Invocation::Compare { .. }
                | Invocation::MergeRequest { .. }
                | Invocation::Unreviewed { .. }
                | Invocation::LastProject
                | Invocation::Help
                | Invocation::Version,
                Some(_),
            ) => Err(MR_NAMES_WITHOUT_REVIEW_OF.to_owned()),
        }
    }
}

/// Which of the three `--mr-*` flags an argument is.
#[derive(Clone, Copy)]
enum NameFlag {
    Title,
    Source,
    Target,
}

/// The `--mr-*` flags seen so far, each at most once.
#[derive(Default)]
struct NameFlags {
    title: Option<String>,
    source: Option<String>,
    target: Option<String>,
}

impl NameFlags {
    fn with(mut self, flag: NameFlag, value: &str) -> Result<NameFlags, String> {
        let held = match flag {
            NameFlag::Title => &mut self.title,
            NameFlag::Source => &mut self.source,
            NameFlag::Target => &mut self.target,
        };
        if held.is_some() {
            return Err(MR_NAMES_APART.to_owned());
        }
        *held = Some(value.to_owned());
        Ok(self)
    }

    fn names(self) -> Result<Option<MergeRequestNames>, String> {
        match (self.title, self.source, self.target) {
            (Some(title), Some(source), Some(target)) => Ok(Some(MergeRequestNames {
                title,
                source,
                target,
            })),
            (None, None, None) => Ok(None),
            _ => Err(MR_NAMES_APART.to_owned()),
        }
    }
}

/// The flag `arg` is, and its value: everything after the prefix.
fn name_flag(arg: &str) -> Option<(NameFlag, &str)> {
    let flags = [
        (MR_TITLE_FLAG, NameFlag::Title),
        (MR_SOURCE_FLAG, NameFlag::Source),
        (MR_TARGET_FLAG, NameFlag::Target),
    ];
    flags
        .into_iter()
        .find_map(|(prefix, flag)| Some((flag, arg.strip_prefix(prefix)?)))
}

fn merge_request_of(text: &str) -> Result<RangeOf, String> {
    if let Some((project, iid)) = text.rsplit_once('!')
        && !project.is_empty()
        && let Some(iid) = merge_request_number(iid)
    {
        return Ok(RangeOf::MergeRequest {
            project: project.to_owned(),
            iid: iid.0,
            names: None,
        });
    }
    Err(format!(
        "{REVIEW_OF_FLAG}{text}: give <group/project>!<iid>"
    ))
}

/// The arguments read so far; a flag's refusal waits until every argument is read, so `--help` and `--version` win.
struct Seen {
    repo: Option<PathBuf>,
    last_project: bool,
    other_arguments: usize,
    start: StartScreen,
    unreviewed: bool,
    window: Result<Window, String>,
    range_of: Result<RangeOf, String>,
    names: Result<NameFlags, String>,
    review_of_or_names: bool,
}

pub(crate) fn parse(args: Vec<OsString>, started_by: StartedBy) -> Result<Invocation, String> {
    let mut args = args.into_iter();
    let mut seen = Seen::new();
    while let Some(arg) = args.next() {
        if seen.took_launcher_mark(&arg) {
            continue;
        }
        match arg.to_str() {
            Some("--help") => return Ok(Invocation::Help),
            Some("--version") => return Ok(Invocation::Version),
            Some("--diff") => seen.window = seen.window.and_then(Window::with_compare),
            Some("--mr") => seen.start = StartScreen::MergeRequests,
            Some("--unreviewed") => seen.unreviewed = true,
            Some("--repo") => {
                let repo = args.next().ok_or("--repo needs a path")?;
                seen.repo = Some(PathBuf::from(repo));
            }
            Some(text) if let Some(range) = text.strip_prefix(RANGE_FLAG) => {
                seen.window = seen.window.and_then(|window| window.with_range(range));
            }
            Some(text) if let Some(number) = text.strip_prefix(MERGE_REQUEST_FLAG) => {
                seen.window = seen
                    .window
                    .and_then(|window| window.with_merge_request(number));
            }
            Some(text) if let Some(review) = text.strip_prefix(REVIEW_OF_FLAG) => {
                seen.review_of_or_names = true;
                seen.range_of = seen
                    .range_of
                    .and_then(|range_of| range_of.with_review_of(review));
            }
            Some(text) if let Some((flag, value)) = name_flag(text) => {
                seen.review_of_or_names = true;
                seen.names = seen.names.and_then(|names| names.with(flag, value));
            }
            _ => return Err(format!("unknown argument {}", arg.to_string_lossy())),
        }
    }
    seen.invocation(started_by)
}

impl Seen {
    fn new() -> Seen {
        Seen {
            repo: None,
            last_project: false,
            other_arguments: 0,
            start: StartScreen::Files,
            unreviewed: false,
            window: Ok(Window::Merge),
            range_of: Ok(RangeOf::SideNames),
            names: Ok(NameFlags::default()),
            review_of_or_names: false,
        }
    }

    /// `--last-project` noted or a process serial number skipped: true. Any other argument is counted: false.
    fn took_launcher_mark(&mut self, arg: &OsStr) -> bool {
        match arg.to_str() {
            Some(LAST_PROJECT_FLAG) => self.last_project = true,
            Some(text) if text.starts_with(PROCESS_SERIAL_NUMBER) => {}
            Some(_) | None => {
                self.other_arguments += 1;
                return false;
            }
        }
        true
    }

    /// The launcher's rule first, then the window's refusals, then `--review-of`'s, the `--mr-*` names' and
    /// `--unreviewed`'s.
    fn invocation(self, started_by: StartedBy) -> Result<Invocation, String> {
        let alone = self.other_arguments == 0;
        match (self.last_project, alone, started_by) {
            (true, false, _) => return Err(LAST_PROJECT_ALONE.to_owned()),
            (true, true, _) | (false, true, StartedBy::Launcher) => {
                return Ok(Invocation::LastProject);
            }
            (false, false, _) | (false, true, StartedBy::Command) => {}
        }
        let window = self.window?.started_on(self.start);
        if let Window::MergeRequest(_) = window
            && self.review_of_or_names
        {
            return Err(MERGE_REQUEST_NAMES_ITSELF.to_owned());
        }
        let invocation = invocation(window, self.repo, self.range_of?, self.start)?;
        let invocation = invocation.named(self.names?.names()?)?;
        if self.unreviewed {
            return unreviewed(invocation);
        }
        Ok(invocation)
    }
}

/// `--unreviewed` with `invocation`: a merge request's paths, printed without a window, so without `--mr`.
fn unreviewed(invocation: Invocation) -> Result<Invocation, String> {
    match invocation {
        Invocation::MergeRequest {
            start: StartScreen::MergeRequests,
            ..
        } => Err(unreviewed_takes_no("--mr")),
        Invocation::MergeRequest { iid, repo, .. } => Ok(Invocation::Unreviewed { iid, repo }),
        Invocation::Merge { .. }
        | Invocation::Compare { .. }
        | Invocation::Range { .. }
        | Invocation::Unreviewed { .. }
        | Invocation::LastProject
        | Invocation::Help
        | Invocation::Version => Err(UNREVIEWED_WITHOUT_MERGE_REQUEST.to_owned()),
    }
}

fn unreviewed_takes_no(flag: &str) -> String {
    format!("--unreviewed opens no window and takes no {flag}")
}

#[cfg(test)]
mod tests;
