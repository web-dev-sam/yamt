//! Desktop shell: one window over a `MergeSession`, whose exit status says whether the merge is resolved, or
//! with `--diff` one compare window over the stored tabs, or with `--diff=<range>` one read-only commit range
//! (with the AI switch on, an AI agent in its own checkout); the compare and range windows list the GitLab project's
//! merge requests and open one's changes in a second yamt; a launcher start opens the last project's merge requests.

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
mod last_project;
#[cfg(any(target_os = "macos", all(test, unix)))]
mod login_path;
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
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod start_environment;
mod start_script;
mod unreviewed;
mod window;

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use specta_typescript::Typescript;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::filter::LevelFilter;

use crate::args::{Invocation, START_FOLDER, StartScreen, StartedBy, USAGE};
use crate::merge_requests::NoProject;
use crate::outcome::{Ending, Startup, startup};

const LOG_FILTER_VAR: &str = "YAMT_LOG";
/// Set by Launch Services from the macOS bundle's Info.plist `LSEnvironment`: a Dock or Finder start.
pub(crate) const LAUNCHER_VAR: &str = "YAMT_LAUNCHER";

#[must_use]
pub fn run() -> ExitCode {
    #[cfg(target_os = "linux")]
    graphics::disable_dmabuf_on_nvidia();
    let started = started_by(std::env::var_os(LAUNCHER_VAR).as_deref());
    #[cfg(target_os = "macos")]
    let shell_path = login_path::asks_login_shell(started).then(login_path::take_login_shell_path);
    let invocation = args::parse(std::env::args_os().skip(1).collect(), started);
    init_tracing(log_default(&invocation));
    #[cfg(target_os = "macos")]
    log_login_path(shell_path);
    run_invocation(invocation)
}

/// `YAMT_LAUNCHER` set and not empty: Launch Services started yamt.
fn started_by(launcher_variable: Option<&OsStr>) -> StartedBy {
    match launcher_variable {
        Some(value) if !value.is_empty() => StartedBy::Launcher,
        Some(_) | None => StartedBy::Command,
    }
}

#[cfg(target_os = "macos")]
fn log_login_path(taken: Option<Result<String, String>>) {
    match taken {
        Some(Ok(path)) => tracing::info!(%path, "PATH from the login shell"),
        Some(Err(why)) => tracing::warn!(%why, "PATH stays as Launch Services set it"),
        None => {}
    }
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
        Ok(Invocation::Compare { start }) => {
            window::run_compare(Ok(from_start_dir(PathBuf::from(START_FOLDER))), start).report()
        }
        Ok(Invocation::LastProject) => {
            window::run_compare(remembered_folder(), StartScreen::MergeRequests).report()
        }
        Ok(Invocation::Merge { repo }) => merge(&from_start_dir(repo)).report(),
        Ok(Invocation::Range {
            spec,
            repo,
            start,
            range_of,
        }) => range::run_range(&from_start_dir(repo), &spec, start, range_of).report(),
        Ok(Invocation::MergeRequest { iid, repo, start }) => {
            range::run_merge_request(&from_start_dir(repo), iid, start).report()
        }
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
            | Invocation::LastProject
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

/// The folder a launcher start opens, or why there is none.
fn remembered_folder() -> Result<PathBuf, NoProject> {
    match window::yamt_folder() {
        Ok(yamt_folder) => last_project::launcher_folder(&yamt_folder),
        Err(problem) => {
            tracing::warn!(%problem, "no last project without a data folder");
            Err(NoProject::NotRemembered)
        }
    }
}

pub fn export_bindings(path: &Path) -> Result<(), specta_typescript::Error> {
    commands::specta_builder::<tauri::Wry>().export(Typescript::default(), path)
}

fn merge(repo: &Path) -> Ending {
    match startup(repo) {
        Startup::Merge { session, claim } => {
            remember_merge_root(session.root());
            let ending = window::run(session);
            drop(claim);
            ending
        }
        Startup::Done(ending) => ending,
    }
}

fn remember_merge_root(root: &Path) {
    match window::yamt_folder() {
        Ok(yamt_folder) => last_project::remember(&yamt_folder, root),
        Err(problem) => tracing::warn!(%problem, "the merge's root is not remembered"),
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
        assert_eq!(log_default(&Ok(Invocation::LastProject)), LevelFilter::INFO);
    }

    #[test]
    fn only_a_set_launcher_variable_is_a_launch_services_start() {
        assert_eq!(started_by(None), StartedBy::Command);
        assert_eq!(started_by(Some(OsStr::new(""))), StartedBy::Command);
        assert_eq!(started_by(Some(OsStr::new("1"))), StartedBy::Launcher);
    }

    #[test]
    fn the_macos_bundle_marks_a_launch_services_start() {
        let config: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        assert_eq!(config["bundle"]["macOS"]["infoPlist"], "Info.plist");
        let plist = include_str!("../Info.plist");
        let environment = plist
            .split_once("<key>LSEnvironment</key>")
            .map(|(_, after)| after)
            .unwrap();
        let launcher = format!("<key>{LAUNCHER_VAR}</key>\n\t\t<string>1</string>");
        assert!(environment.contains(&launcher), "{plist}");
        let path = "<key>PATH</key>\n\t\t<string>/opt/homebrew/bin:";
        assert!(environment.contains(path), "{plist}");
    }

    // `dirs::data_dir()` is `$XDG_DATA_HOME` on Linux (dirs 6 docs, `data_dir`).
    #[cfg(target_os = "linux")]
    mod in_a_data_folder {
        use yamt_conflict_repo::{TempDir, run_ignored_in_child};

        use super::*;

        const REMEMBER_TEST: &str =
            "tests::in_a_data_folder::the_merge_s_root_is_what_a_launcher_start_opens";

        #[test]
        fn a_launcher_start_opens_the_root_the_last_merge_remembered() {
            let data = TempDir::new().unwrap();

            let ran = run_ignored_in_child(&[REMEMBER_TEST], |child| {
                child.env("XDG_DATA_HOME", data.path());
            });

            ran.unwrap_or_else(|error| panic!("{error}"));
        }

        #[test]
        #[ignore = "run by a_launcher_start_opens_the_root_the_last_merge_remembered"]
        fn the_merge_s_root_is_what_a_launcher_start_opens() {
            assert_eq!(remembered_folder(), Err(NoProject::NotRemembered));
            let project = TempDir::new().unwrap();

            remember_merge_root(project.path());

            assert_eq!(remembered_folder(), Ok(project.path().to_owned()));
        }
    }
}
