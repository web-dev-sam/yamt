use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use yamt_merge_requests::{Glab, MergeRequestIid, merge_request_changes};
use yamt_reviewed::{ReviewOf, unreviewed_paths};

use crate::merge_request_lookup::{gitlab_repository_in, refusal_line};
use crate::outcome::{Ending, Exit};
use crate::range::reviewed_folder;
use crate::window::yamt_folder;

/// `yamt --diff=!<iid> --unreviewed`: the whole list first, then each path and '\n' on stdout (nothing when none),
/// exit 0; a refusal `yamt: <line>` on stderr, exit 2, stdout empty; a reader gone (`BrokenPipe`) exits 0 quietly,
/// another write error is one line, exit 2.
pub(crate) fn print_unreviewed(folder: &Path, iid: MergeRequestIid) -> ExitCode {
    let listed = yamt_folder().and_then(|yamt_folder| {
        let reviewed_dir = reviewed_folder(&yamt_folder);
        unreviewed(folder, Glab::find().as_ref(), iid, &reviewed_dir)
    });
    let ending = match listed {
        Ok(paths) => ending_after_writing(write_paths(&mut io::stdout().lock(), &paths)),
        Err(line) => Ending::failure(line),
    };
    ending.report()
}

/// The paths of merge request `iid`'s files whose mark in `reviewed_dir` is not Reviewed, in its list's order; the
/// marks are read without the window's lock, so a window showing it does not stop this.
fn unreviewed(
    folder: &Path,
    glab: Option<&Glab>,
    iid: MergeRequestIid,
    reviewed_dir: &Path,
) -> Result<Vec<String>, String> {
    let repository = gitlab_repository_in(folder)?;
    let changes =
        merge_request_changes(&repository, glab, iid).map_err(|reply| refusal_line(&reply, iid))?;
    let range = changes.resolved.list().map_err(|error| error.to_string())?;
    let review = ReviewOf::MergeRequest {
        project: changes.to_open.project,
        iid: iid.0,
    };
    unreviewed_paths(reviewed_dir, &review, &range).map_err(|error| error.to_string())
}

fn write_paths(out: &mut impl Write, paths: &[String]) -> io::Result<()> {
    for path in paths {
        out.write_all(path.as_bytes())?;
        out.write_all(b"\n")?;
    }
    out.flush()
}

/// A reader that stopped reading (`yamt … | head -1`) got what it wanted: exit 0 without a word.
fn ending_after_writing(written: io::Result<()>) -> Ending {
    match written {
        Ok(()) => Ending {
            exit: Exit::Success,
            message: None,
        },
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => Ending {
            exit: Exit::Success,
            message: None,
        },
        Err(error) => Ending::failure(format!("cannot write the paths: {error}")),
    }
}

#[cfg(test)]
mod tests;
