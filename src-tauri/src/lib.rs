//! Desktop shell: one window over a `MergeSession`, whose exit status says whether the merge is resolved, or
//! with `--diff` one compare window over the stored tabs, or with `--diff=<range>` one read-only commit range
//! (with `--ai`, an AI agent in its own checkout); the compare and range windows list the GitLab project's merge
//! requests and open one's changes in a second yamt.

mod ai;
#[cfg(target_os = "linux")]
mod appimage;
mod args;
mod clipboard;
mod commands;
mod compare;
#[cfg(test)]
#[cfg(unix)]
mod fake_gitlab;
#[cfg(target_os = "linux")]
mod font_rendering;
mod frontend_log;
#[cfg(target_os = "linux")]
mod graphics;
mod ipc_error;
mod merge;
mod merge_request_lookup;
mod merge_requests;
#[cfg(test)]
mod mock_window;
mod outcome;
mod range;
mod review;
mod reviewed;
mod second_window;
mod servers;
mod settings;
mod start_script;
mod unreviewed;
mod window;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use specta_typescript::Typescript;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::filter::LevelFilter;

use crate::args::{Invocation, START_FOLDER, USAGE};
use crate::outcome::{Ending, Startup, startup};

const LOG_FILTER_VAR: &str = "YAMT_LOG";
const AI_VAR: &str = "YAMT_AI";

#[must_use]
pub fn run() -> ExitCode {
    #[cfg(target_os = "linux")]
    graphics::disable_dmabuf_on_nvidia();
    let ai_variable = std::env::var_os(AI_VAR);
    let invocation = args::parse(
        std::env::args_os().skip(1).collect(),
        ai_variable.as_deref(),
    );
    init_tracing(log_default(&invocation));
    run_invocation(invocation)
}

fn run_invocation(invocation: Result<Invocation, String>) -> ExitCode {
    match invocation {
        Ok(Invocation::Help) => {
            print!("{USAGE}");
            ExitCode::SUCCESS
        }
        Ok(Invocation::Version) => {
            println!("yamt {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Ok(Invocation::Compare { ai, start }) => {
            window::run_compare(&from_start_dir(PathBuf::from(START_FOLDER)), ai, start).report()
        }
        Ok(Invocation::Merge { repo }) => merge(&from_start_dir(repo)).report(),
        Ok(Invocation::Range {
            spec,
            repo,
            ai,
            start,
            range_of,
        }) => range::run_range(&from_start_dir(repo), &spec, ai, start, range_of).report(),
        Ok(Invocation::MergeRequest {
            iid,
            repo,
            ai,
            start,
        }) => range::run_merge_request(&from_start_dir(repo), iid, ai, start).report(),
        Ok(Invocation::Unreviewed { iid, repo }) => {
            unreviewed::print_unreviewed(&from_start_dir(repo), iid)
        }
        Err(problem) => Ending::failure(format!("{problem}\n{USAGE}")).report(),
    }
}

/// `--unreviewed` prints its paths or its one refusal on stderr and nothing else unless `YAMT_LOG` asks for logs.
fn log_default(invocation: &Result<Invocation, String>) -> LevelFilter {
    match invocation {
        Ok(Invocation::Unreviewed { .. }) => LevelFilter::OFF,
        Ok(
            Invocation::Merge { .. }
            | Invocation::Compare { .. }
            | Invocation::Range { .. }
            | Invocation::MergeRequest { .. }
            | Invocation::Help
            | Invocation::Version,
        )
        | Err(_) => LevelFilter::INFO,
    }
}

/// A window's folder as given, read from where yamt was started: an `AppImage` runs inside its own mount.
fn from_start_dir(folder: PathBuf) -> PathBuf {
    #[cfg(target_os = "linux")]
    let folder = appimage::repo_from_start_dir(folder);
    folder
}

pub fn export_bindings(path: &Path) -> Result<(), specta_typescript::Error> {
    commands::specta_builder::<tauri::Wry>().export(Typescript::default(), path)
}

fn merge(repo: &Path) -> Ending {
    match startup(repo) {
        Startup::Merge { session, claim } => {
            let ending = window::run(session);
            drop(claim);
            ending
        }
        Startup::Done(ending) => ending,
    }
}

fn init_tracing(default: LevelFilter) {
    let filter = EnvFilter::builder()
        .with_default_directive(default.into())
        .with_env_var(LOG_FILTER_VAR)
        .from_env_lossy();
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .init();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outside_an_appimage_a_window_s_folder_stays_as_given() {
        assert_eq!(
            from_start_dir(PathBuf::from(START_FOLDER)),
            PathBuf::from(".")
        );
        assert_eq!(from_start_dir(PathBuf::from("sub")), PathBuf::from("sub"));
    }

    #[test]
    fn only_unreviewed_logs_nothing_by_default() {
        let unreviewed = Ok(Invocation::Unreviewed {
            iid: yamt_merge_requests::MergeRequestIid(12),
            repo: PathBuf::from(START_FOLDER),
        });
        assert_eq!(log_default(&unreviewed), LevelFilter::OFF);
        assert_eq!(log_default(&Ok(Invocation::Help)), LevelFilter::INFO);
        assert_eq!(log_default(&Err("no".to_owned())), LevelFilter::INFO);
    }
}
