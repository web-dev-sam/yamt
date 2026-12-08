use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;

use yamt_merge_requests::{OpenReply, RangeToOpen};

use crate::LAUNCHER_VAR;

/// Starts a second yamt on the range, `yamt --diff=<spec> --repo <root> --review-of=<project>!<iid>
/// --mr-title=<title> --mr-source=<source> --mr-target=<target>`; the AI comes from its settings, never an argument.
pub(crate) fn start_range(range: &RangeToOpen) -> OpenReply {
    match spawn(range_arguments(range), &range.root) {
        Ok(()) => OpenReply::Opened,
        Err(message) => OpenReply::StartFailed { message },
    }
}

/// Starts a second yamt on the merge in `root`, `yamt --repo <root>`; `Err` is why it did not start.
pub(crate) fn start_merge(root: &Path) -> Result<(), String> {
    spawn(merge_arguments(root), root)
}

/// Starts yamt with `arguments` in `root` on its own; a thread waits for its exit.
fn spawn(arguments: Vec<OsString>, root: &Path) -> Result<(), String> {
    let exe = std::env::current_exe()
        .map_err(|error| format!("cannot find yamt's own program: {error}"))?;
    let mut command = second_yamt(program(running_appimage(), exe), arguments, root);
    tracing::info!(program = ?command.get_program(), arguments = ?command.get_args(), "starting a second window");
    let child = command
        .spawn()
        .map_err(|error| format!("cannot start {}: {error}", command.get_program().display()))?;
    reap(child);
    Ok(())
}

/// `program` with `arguments` in `root`, in a process group of its own, so it outlives this one and the terminal;
/// without `YAMT_LAUNCHER`, since a second window is a command start.
fn second_yamt(program: PathBuf, arguments: Vec<OsString>, root: &Path) -> Command {
    let mut command = Command::new(program);
    command
        .args(arguments)
        .current_dir(root)
        .env_remove(LAUNCHER_VAR)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::inherit());
    detach(&mut command);
    command
}

fn range_arguments(range: &RangeToOpen) -> Vec<OsString> {
    vec![
        format!("--diff={}", range.spec).into(),
        "--repo".into(),
        range.root.clone().into(),
        format!("--review-of={}!{}", range.project, range.iid.0).into(),
        format!("--mr-title={}", range.names.title).into(),
        format!("--mr-source={}", range.names.source).into(),
        format!("--mr-target={}", range.names.target).into(),
    ]
}

fn merge_arguments(root: &Path) -> Vec<OsString> {
    vec!["--repo".into(), root.into()]
}

/// The program a second yamt runs: the `AppImage` file when this one runs from it, else this binary.
fn program(appimage: Option<PathBuf>, exe: PathBuf) -> PathBuf {
    appimage.unwrap_or(exe)
}

#[cfg(target_os = "linux")]
fn running_appimage() -> Option<PathBuf> {
    crate::appimage::running_appimage()
}

#[cfg(not(target_os = "linux"))]
fn running_appimage() -> Option<PathBuf> {
    None
}

#[cfg(unix)]
fn detach(command: &mut Command) {
    use std::os::unix::process::CommandExt;
    command.process_group(0);
}

// Process creation flags (Microsoft Learn, "Process Creation Flags"): no console of the parent's, and a group of
// its own, so closing the parent's console does not end it.
#[cfg(windows)]
const DETACHED_PROCESS: u32 = 0x0000_0008;
#[cfg(windows)]
const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
#[cfg(windows)]
const DETACH_FLAGS: u32 = DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP;

#[cfg(windows)]
fn detach(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    command.creation_flags(DETACH_FLAGS);
}

fn reap(mut child: Child) {
    thread::spawn(move || match child.wait() {
        Ok(status) => tracing::info!(%status, "a window this one started ended"),
        Err(error) => tracing::warn!(%error, "a window this one started was not waited for"),
    });
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;

    use yamt_merge_requests::MergeRequestIid;
    use yamt_range::{MergeRequestNames, RangeSpec};

    use super::*;
    use crate::args::{Invocation, RangeOf, StartScreen, StartedBy};
    use crate::range::MergeRequestWindow;

    const EXE: &str = "/tmp/.mount_yamtAbC/usr/bin/yamt";
    const APPIMAGE: &str = "/home/sam/yamt.AppImage";
    const ROOT: &str = "/home/sam/taskboard";
    const SPEC: &str =
        "531ea52dfb892e20206010fb6cd6161d9c88964a..6ea97d8eee3a6a962d0411a0ed0f8d28ac90fc19";
    const PROJECT: &str = "taskboard/taskboard";
    const IID: u32 = 13;
    const NASTY_TITLE: &str = "--diff=x \"it's\" = −\n!7 é";

    fn names() -> MergeRequestNames {
        MergeRequestNames {
            title: NASTY_TITLE.to_owned(),
            source: "sam:feature".to_owned(),
            target: "main".to_owned(),
        }
    }

    fn range_to_open() -> RangeToOpen {
        RangeToOpen {
            root: ROOT.into(),
            spec: SPEC.to_owned(),
            project: PROJECT.to_owned(),
            iid: MergeRequestIid(IID),
            names: names(),
        }
    }

    #[test]
    fn the_second_yamt_is_asked_for_the_range_in_its_repository_with_the_windows_marks_and_names() {
        let arguments = range_arguments(&range_to_open());
        assert!(
            !arguments.contains(&OsString::from("--ai")),
            "{arguments:?}"
        );

        let wanted = Invocation::Range {
            spec: RangeSpec::parse(SPEC).unwrap(),
            repo: ROOT.into(),
            start: StartScreen::Files,
            range_of: RangeOf::MergeRequest {
                project: PROJECT.to_owned(),
                iid: IID,
                names: Some(names()),
            },
        };
        assert_eq!(
            crate::args::parse(arguments, StartedBy::Command),
            Ok(wanted)
        );
    }

    #[test]
    fn the_terminal_s_merge_request_window_is_the_one_the_page_starts() {
        let range = range_to_open();
        let Ok(Invocation::Range {
            spec,
            repo,
            range_of,
            ..
        }) = crate::args::parse(range_arguments(&range), StartedBy::Command)
        else {
            panic!("not a range window");
        };

        let page_s = MergeRequestWindow {
            root: repo,
            spec,
            range_of,
        };
        assert_eq!(MergeRequestWindow::of(range), Ok(page_s));
    }

    #[test]
    fn the_second_yamt_is_asked_for_the_merge_in_its_repository() {
        let arguments = merge_arguments(Path::new(ROOT));

        assert_eq!(arguments, [OsString::from("--repo"), OsString::from(ROOT)]);
        let wanted = Invocation::Merge { repo: ROOT.into() };
        assert_eq!(
            crate::args::parse(arguments, StartedBy::Command),
            Ok(wanted)
        );
    }

    #[test]
    fn a_second_yamt_is_a_command_start_whatever_started_this_one() {
        let command = second_yamt(
            EXE.into(),
            merge_arguments(Path::new(ROOT)),
            Path::new(ROOT),
        );

        let launcher: Vec<_> = command
            .get_envs()
            .filter(|(name, _)| *name == LAUNCHER_VAR)
            .collect();
        assert_eq!(launcher, [(OsStr::new(LAUNCHER_VAR), None)]);
    }

    #[test]
    fn a_merge_window_that_cannot_start_answers_why() {
        let folder = yamt_conflict_repo::TempDir::new().unwrap();
        let missing = folder.path().join("missing");

        let message = start_merge(&missing).unwrap_err();

        assert!(message.starts_with("cannot start "), "{message}");
    }

    #[test]
    fn a_second_yamt_starts_from_the_appimage_when_there_is_one() {
        assert_eq!(
            program(Some(APPIMAGE.into()), EXE.into()),
            PathBuf::from(APPIMAGE)
        );
        assert_eq!(program(None, EXE.into()), PathBuf::from(EXE));
    }

    #[test]
    fn outside_an_appimage_a_second_yamt_starts_from_this_binary() {
        assert_eq!(running_appimage(), None);
    }

    #[cfg(target_os = "linux")]
    mod inside_an_appimage {
        use yamt_conflict_repo::run_ignored_in_child;

        use super::*;

        const CHOICE_TEST: &str =
            "second_window::tests::inside_an_appimage::the_program_is_the_appimage_file";

        #[test]
        fn a_second_yamt_starts_from_the_appimage_file_its_variables_name() {
            let exe = std::env::current_exe().unwrap();
            let appdir = exe.parent().unwrap().to_owned();

            let ran = run_ignored_in_child(&[CHOICE_TEST], |child| {
                child.env("APPIMAGE", APPIMAGE).env("APPDIR", appdir);
            });

            ran.unwrap_or_else(|error| panic!("{error}"));
        }

        #[test]
        #[ignore = "run by a_second_yamt_starts_from_the_appimage_file_its_variables_name"]
        fn the_program_is_the_appimage_file() {
            let exe = std::env::current_exe().unwrap();

            assert_eq!(program(running_appimage(), exe), PathBuf::from(APPIMAGE));
        }
    }

    #[cfg(windows)]
    #[test]
    fn the_detach_flags_are_detached_process_and_a_new_process_group() {
        assert_eq!(DETACH_FLAGS, 0x0000_0208);
    }

    // A process group of its own: its id is the process's (setpgid(2) with pgid 0).
    #[cfg(unix)]
    #[test]
    fn a_detached_child_leads_a_process_group_of_its_own() {
        let mut command = Command::new("sh");
        command.args(["-c", "ps -o pid= -o pgid= -p $$"]);
        detach(&mut command);

        let output = command.output().unwrap();

        let text = String::from_utf8(output.stdout).unwrap();
        let ids: Vec<&str> = text.split_whitespace().collect();
        assert_eq!(ids.len(), 2, "{text}");
        assert_eq!(ids[0], ids[1], "{text}");
    }

    // An exited child stays in /proc as a zombie (proc(5), state Z) until its parent waits for it.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_started_child_that_exits_is_waited_for() {
        use std::time::{Duration, Instant};
        const REAP_WAIT: Duration = Duration::from_secs(10);
        const POLL: Duration = Duration::from_millis(10);
        let child = Command::new("true").spawn().unwrap();
        let stat = PathBuf::from(format!("/proc/{}/stat", child.id()));

        reap(child);

        let deadline = Instant::now() + REAP_WAIT;
        while std::fs::read_to_string(&stat).is_ok() {
            assert!(Instant::now() < deadline, "never waited for");
            thread::sleep(POLL);
        }
    }
}
