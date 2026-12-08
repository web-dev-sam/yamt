use std::ffi::{OsStr, OsString};
use std::fs::{self, File};
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use crate::args::StartedBy;

const START_MARKER: &str = "__YAMT_PATH_START__";
const END_MARKER: &str = "__YAMT_PATH_END__";
#[cfg(target_os = "macos")]
const SHELL_VAR: &str = "SHELL";
const DEFAULT_SHELL: &str = "/bin/zsh";
#[cfg(target_os = "macos")]
const PATH_VAR: &str = "PATH";
#[cfg(target_os = "macos")]
const SHELL_WAIT: Duration = Duration::from_secs(5);
const POLL: Duration = Duration::from_millis(20);

/// Only a launcher start asks the login shell for `PATH`: a command start already has its terminal's.
pub(crate) fn asks_login_shell(started: StartedBy) -> bool {
    match started {
        StartedBy::Launcher => true,
        StartedBy::Command => false,
    }
}

/// A macOS launcher start gets Launch Services' `PATH` (the bundle's Info.plist); this asks the user's login shell
/// for the one a terminal has, so glab, git and the language servers are found (plan §2 #210).
/// Runs before logging starts, so it answers what `run()` logs: the `PATH` taken, or why the old one stays.
#[cfg(target_os = "macos")]
pub(crate) fn take_login_shell_path() -> Result<String, String> {
    let shell = login_shell(std::env::var_os(SHELL_VAR));
    let output_file = std::env::temp_dir().join(format!("yamt-login-path.{}", std::process::id()));
    let path = login_shell_path(&shell, SHELL_WAIT, &output_file)?;
    crate::start_environment::set_before_any_thread(PATH_VAR, &path);
    Ok(path)
}

/// The login shell: `SHELL` when it is set and not empty, else zsh.
fn login_shell(shell_variable: Option<OsString>) -> OsString {
    shell_variable
        .filter(|shell| !shell.is_empty())
        .unwrap_or_else(|| DEFAULT_SHELL.into())
}

/// The `PATH` that `shell -i -l -c` prints between the two markers, its stdout in `output_file` (a process the start
/// files leave running keeps no pipe open; the file is removed), stdin null, stderr dropped; killed after `wait`.
/// `Err` says why there is none.
fn login_shell_path(shell: &OsStr, wait: Duration, output_file: &Path) -> Result<String, String> {
    let printed = run_shell(shell, wait, output_file);
    let output = fs::read(output_file);
    fs::remove_file(output_file).ok();
    printed?;
    let output = output.map_err(|error| format!("cannot read the shell's output: {error}"))?;
    path_between_markers(&String::from_utf8_lossy(&output))
        .map(str::to_owned)
        .ok_or_else(|| format!("{} printed no PATH between the markers", shell.display()))
}

/// Runs `shell` printing `PATH` between the markers with no newline, so what its start files print stays outside them.
fn run_shell(shell: &OsStr, wait: Duration, output_file: &Path) -> Result<(), String> {
    let stdout = File::create(output_file)
        .map_err(|error| format!("cannot create {}: {error}", output_file.display()))?;
    let print_path = format!("printf '%s%s%s' {START_MARKER} \"$PATH\" {END_MARKER}");
    let mut child = Command::new(shell)
        .args(["-i", "-l", "-c", print_path.as_str()])
        .stdin(Stdio::null())
        .stdout(stdout)
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| format!("cannot start {}: {error}", shell.display()))?;
    let deadline = Instant::now() + wait;
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => return Ok(()),
            Ok(Some(status)) => return Err(format!("{} ended with {status}", shell.display())),
            Ok(None) if Instant::now() < deadline => thread::sleep(POLL),
            Ok(None) => {
                child.kill().ok();
                child.wait().ok();
                return Err(format!("{} did not answer in {wait:?}", shell.display()));
            }
            Err(error) => return Err(format!("cannot wait for {}: {error}", shell.display())),
        }
    }
}

/// The text between the first start marker and the end marker after it, when it is not empty.
fn path_between_markers(output: &str) -> Option<&str> {
    let (_, after_start) = output.split_once(START_MARKER)?;
    let (path, _) = after_start.split_once(END_MARKER)?;
    (!path.is_empty()).then_some(path)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use yamt_conflict_repo::TempDir;

    use super::*;

    const WAIT: Duration = Duration::from_secs(5);
    const TEXT_FILE_BUSY_TRIES: u32 = 20;

    #[test]
    fn the_path_is_the_text_between_the_markers() {
        let noisy = "Last login: Mon\nwelcome\n__YAMT_PATH_START__/opt/homebrew/bin:/usr/bin__YAMT_PATH_END__\nbye\n";
        assert_eq!(
            path_between_markers(noisy),
            Some("/opt/homebrew/bin:/usr/bin")
        );
        assert_eq!(
            path_between_markers("__YAMT_PATH_START__/a__YAMT_PATH_END__"),
            Some("/a")
        );
    }

    #[test]
    fn a_missing_marker_or_an_empty_value_is_no_path() {
        assert_eq!(path_between_markers("/usr/bin"), None);
        assert_eq!(path_between_markers("__YAMT_PATH_START__/usr/bin"), None);
        assert_eq!(path_between_markers("/usr/bin__YAMT_PATH_END__"), None);
        assert_eq!(
            path_between_markers("__YAMT_PATH_END__/a__YAMT_PATH_START__"),
            None
        );
        assert_eq!(
            path_between_markers("__YAMT_PATH_START____YAMT_PATH_END__"),
            None
        );
    }

    #[test]
    fn only_a_launcher_start_asks_the_login_shell() {
        assert!(asks_login_shell(StartedBy::Launcher));
        assert!(!asks_login_shell(StartedBy::Command));
    }

    #[test]
    fn the_login_shell_is_shell_when_set_and_not_empty_else_zsh() {
        assert_eq!(
            login_shell(Some("/opt/fish".into())),
            OsString::from("/opt/fish")
        );
        assert_eq!(
            login_shell(Some(OsString::new())),
            OsString::from("/bin/zsh")
        );
        assert_eq!(login_shell(None), OsString::from("/bin/zsh"));
    }

    /// A stand-in login shell named `name`: `body`, as `sh` runs it, with the four arguments yamt passes as `$1`–`$4`.
    fn fake_shell(folder: &Path, name: &str, body: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let shell = folder.join(name);
        fs::write(&shell, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(&shell, fs::Permissions::from_mode(0o755)).unwrap();
        shell
    }

    // A script just written may be "Text file busy" (ETXTBSY, execve(2)) while another test thread's fork still holds
    // its write descriptor: such a start is tried again.
    fn path_from(shell: &Path, wait: Duration) -> Result<String, String> {
        let output_file = shell.with_extension("out");
        let mut path = login_shell_path(shell.as_os_str(), wait, &output_file);
        for _ in 0..TEXT_FILE_BUSY_TRIES {
            match &path {
                Err(why) if why.contains("Text file busy") => {
                    thread::sleep(POLL);
                    path = login_shell_path(shell.as_os_str(), wait, &output_file);
                }
                Ok(_) | Err(_) => break,
            }
        }
        assert!(!output_file.exists(), "the output file stays");
        path
    }

    #[test]
    fn the_login_shell_s_path_is_what_it_prints_after_its_own_noise() {
        let folder = TempDir::new().unwrap();
        let body = r#"[ "$1 $2 $3" = "-i -l -c" ] || exit 9
echo "a start file's greeting"
PATH=/from/the/login/shell:/usr/bin
eval "$4"
echo "a goodbye""#;
        let shell = fake_shell(folder.path(), "zsh", body);

        let path = path_from(&shell, WAIT);

        assert_eq!(path, Ok("/from/the/login/shell:/usr/bin".to_owned()));
    }

    #[test]
    fn a_shell_that_fails_prints_no_markers_or_hangs_leaves_the_path_alone() {
        let folder = TempDir::new().unwrap();
        let failing = fake_shell(folder.path(), "failing", r#"eval "$4"; exit 3"#);
        let failed = path_from(&failing, WAIT).unwrap_err();
        assert!(failed.ends_with("ended with exit status: 3"), "{failed}");

        let quiet = fake_shell(folder.path(), "quiet", "echo /usr/bin");
        let unmarked = path_from(&quiet, WAIT).unwrap_err();
        assert!(
            unmarked.ends_with("printed no PATH between the markers"),
            "{unmarked}"
        );

        let hanging = fake_shell(folder.path(), "hanging", "exec sleep 10");
        let started = Instant::now();
        let hung = path_from(&hanging, Duration::from_millis(200)).unwrap_err();
        assert!(hung.ends_with("did not answer in 200ms"), "{hung}");
        assert!(started.elapsed() < Duration::from_secs(5));

        let absent = path_from(&folder.path().join("no-shell"), WAIT).unwrap_err();
        assert!(absent.starts_with("cannot start "), "{absent}");
    }
}
