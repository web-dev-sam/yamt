use super::window::{DIFF_TWICE, DIFF_WITH_REPO};
use super::*;

fn parsed(args: &[&str]) -> Result<Invocation, String> {
    parsed_by(args, StartedBy::Command)
}

fn parsed_by(args: &[&str], started_by: StartedBy) -> Result<Invocation, String> {
    parse(args.iter().map(OsString::from).collect(), started_by)
}

fn compare(start: StartScreen) -> Invocation {
    Invocation::Compare { start }
}

fn merge_in(repo: &str) -> Invocation {
    Invocation::Merge {
        repo: PathBuf::from(repo),
    }
}

#[test]
fn no_arguments_merge_unless_launch_services_started_yamt() {
    assert_eq!(parsed_by(&[], StartedBy::Command), Ok(merge_in(".")));
    assert_eq!(
        parsed_by(&[], StartedBy::Launcher),
        Ok(Invocation::LastProject)
    );
}

#[test]
fn repo_option_names_the_repository() {
    assert_eq!(
        parsed(&["--repo", "/tmp/some repo"]),
        Ok(Invocation::Merge {
            repo: PathBuf::from("/tmp/some repo")
        })
    );
}

#[test]
fn repo_without_a_value_is_a_usage_error() {
    assert_eq!(parsed(&["--repo"]), Err("--repo needs a path".to_owned()));
}

#[test]
fn unknown_flag_is_a_usage_error() {
    assert_eq!(
        parsed(&["--repo", "p", "--force"]),
        Err("unknown argument --force".to_owned())
    );
}

#[test]
fn help_and_version_win_over_other_arguments() {
    assert_eq!(parsed(&["--repo", "p", "--help"]), Ok(Invocation::Help));
    assert_eq!(parsed(&["--version"]), Ok(Invocation::Version));
}

#[test]
fn diff_opens_the_compare_window() {
    assert_eq!(parsed(&["--diff"]), Ok(compare(StartScreen::Files)));
}

#[test]
fn diff_with_a_repo_in_either_order_is_a_usage_error() {
    let refused = Err(DIFF_WITH_REPO.to_owned());
    assert_eq!(parsed(&["--diff", "--repo", "p"]), refused);
    assert_eq!(parsed(&["--repo", "p", "--diff"]), refused);
}

#[test]
fn help_wins_over_diff() {
    assert_eq!(parsed(&["--diff", "--help"]), Ok(Invocation::Help));
    assert_eq!(
        parsed(&["--diff", "--repo", "p", "--version"]),
        Ok(Invocation::Version)
    );
}

#[test]
fn help_wins_over_a_range_error() {
    assert_eq!(
        parsed(&["--diff", "--diff=a..b", "--help"]),
        Ok(Invocation::Help)
    );
    assert_eq!(
        parsed(&["--diff=main", "--version"]),
        Ok(Invocation::Version)
    );
}

#[test]
fn the_usage_names_diff() {
    assert!(USAGE.contains("       yamt --diff [--mr]\n"), "{USAGE}");
    assert!(USAGE.contains("  --diff  "), "{USAGE}");
}

fn range(text: &str, repo: &str) -> Invocation {
    range_on(text, repo, StartScreen::Files)
}

fn range_on(text: &str, repo: &str, start: StartScreen) -> Invocation {
    Invocation::Range {
        spec: RangeSpec::parse(text).unwrap(),
        repo: PathBuf::from(repo),
        start,
        range_of: RangeOf::SideNames,
    }
}

#[test]
fn a_range_takes_the_current_directory_or_a_repo_in_either_order() {
    assert_eq!(
        parsed(&["--diff=main...feature"]),
        Ok(range("main...feature", "."))
    );
    assert_eq!(
        parsed(&["--diff=a..b", "--repo", "p"]),
        Ok(range("a..b", "p"))
    );
    assert_eq!(
        parsed(&["--repo", "p", "--diff=a..b"]),
        Ok(range("a..b", "p"))
    );
}

#[test]
fn each_malformed_range_is_its_usage_line() {
    let refusals = [
        ("--diff=", "--diff= needs a range, such as main...dev"),
        (
            "--diff=main",
            "--diff=main: a range needs two dots (a..b) or three (a...b); yamt does not compare the working tree",
        ),
        (
            "--diff=a....b",
            r#"--diff=a....b: a range holds one ".." or "...""#,
        ),
        (
            "--diff=a..b..c",
            r#"--diff=a..b..c: a range holds one ".." or "...""#,
        ),
        (
            "--diff=-x..b",
            r#"--diff=-x..b: a side may not start with "-""#,
        ),
    ];
    for (arg, line) in refusals {
        assert_eq!(parsed(&[arg]), Err(line.to_owned()), "{arg}");
    }
}

#[test]
fn diff_and_a_range_or_two_ranges_are_a_usage_error() {
    let refused = Err(
        "give --diff, one --diff=<range> or one merge request (--diff=!<iid> or --mr=<iid>), not more"
            .to_owned(),
    );
    assert_eq!(parsed(&["--diff", "--diff=a..b"]), refused);
    assert_eq!(parsed(&["--diff=a..b", "--diff"]), refused);
    assert_eq!(parsed(&["--diff=a..b", "--diff=a..b"]), refused);
}

#[test]
fn the_usage_names_the_range_forms() {
    assert!(
        USAGE.contains("       yamt --diff=<a>..<b> [--repo <path>] [--mr]\n"),
        "{USAGE}"
    );
    assert!(
        USAGE.contains("       yamt --diff=<a>...<b> [--repo <path>] [--mr]\n"),
        "{USAGE}"
    );
    assert!(USAGE.contains("  --diff=<range>    "), "{USAGE}");
}

#[test]
fn mr_alone_or_with_diff_in_either_order_opens_the_compare_window_on_its_page() {
    let on_the_page = Ok(compare(StartScreen::MergeRequests));
    assert_eq!(parsed(&["--mr"]), on_the_page);
    assert_eq!(parsed(&["--diff", "--mr"]), on_the_page);
    assert_eq!(parsed(&["--mr", "--diff"]), on_the_page);
    assert_eq!(parsed(&["--mr", "--mr"]), on_the_page);
}

#[test]
fn mr_with_a_range_opens_the_range_window_on_its_page() {
    assert_eq!(
        parsed(&["--diff=a..b", "--mr"]),
        Ok(range_on("a..b", ".", StartScreen::MergeRequests))
    );
    assert_eq!(
        parsed(&["--mr", "--diff=a..b", "--repo", "p"]),
        Ok(range_on("a..b", "p", StartScreen::MergeRequests))
    );
}

#[test]
fn mr_with_a_repo_and_no_range_is_refused_as_diff_with_a_repo() {
    let refused = Err(DIFF_WITH_REPO.to_owned());
    assert_eq!(parsed(&["--mr", "--repo", "p"]), refused);
    assert_eq!(parsed(&["--repo", "p", "--mr"]), refused);
}

#[test]
fn help_and_version_win_over_mr() {
    assert_eq!(parsed(&["--mr", "--help"]), Ok(Invocation::Help));
    assert_eq!(parsed(&["--mr", "--version"]), Ok(Invocation::Version));
}

#[test]
fn the_usage_names_mr() {
    assert!(USAGE.contains("       yamt --mr\n"), "{USAGE}");
    assert!(USAGE.contains("  --mr              "), "{USAGE}");
}

#[test]
fn review_of_with_a_range_names_the_merge_request_s_marks() {
    let marked = |project: &str, iid| Invocation::Range {
        spec: RangeSpec::parse("a..b").unwrap(),
        repo: PathBuf::from("."),
        start: StartScreen::Files,
        range_of: RangeOf::MergeRequest {
            project: project.to_owned(),
            iid,
            names: None,
        },
    };
    assert_eq!(
        parsed(&["--diff=a..b", "--review-of=group/sub/project!12"]),
        Ok(marked("group/sub/project", 12))
    );
    assert_eq!(
        parsed(&["--review-of=g/p!7", "--diff=a..b"]),
        Ok(marked("g/p", 7))
    );
    assert_eq!(
        parsed(&["--diff=a..b", "--review-of=g!p!3"]),
        Ok(marked("g!p", 3))
    );
}

#[test]
fn review_of_without_a_range_or_malformed_is_refused() {
    let without_range = Err(REVIEW_OF_WITHOUT_RANGE.to_owned());
    assert_eq!(parsed(&["--review-of=g/p!1"]), without_range);
    assert_eq!(parsed(&["--diff", "--review-of=g/p!1"]), without_range);
    assert_eq!(parsed(&["--review-of=g/p!1", "--mr"]), without_range);
    assert_eq!(parsed(&["--review-of=g/p!1", "--repo", "p"]), without_range);
    for text in ["g/p", "!3", "g/p!0", "g/p!x", "g/p!"] {
        let flag = format!("--review-of={text}");
        let refused = Err(format!("{flag}: give <group/project>!<iid>"));
        assert_eq!(parsed(&["--diff=a..b", &flag]), refused, "{text}");
    }
    assert_eq!(
        parsed(&["--diff=a..b", "--review-of=g/p", "--help"]),
        Ok(Invocation::Help)
    );
}

#[test]
fn a_second_review_of_is_refused_as_a_second_range_is() {
    let refused = Err("give one --review-of=<project>!<iid>".to_owned());
    for second in ["--review-of=g/p!2", "--review-of=g/p!1"] {
        let args = ["--diff=a..b", "--review-of=g/p!1", second];
        assert_eq!(parsed(&args), refused, "{second}");
    }
}

#[test]
fn the_usage_names_review_of() {
    assert!(
        USAGE.contains("  --review-of=<project>!<iid>  with --diff=<range>: "),
        "{USAGE}"
    );
}

const NASTY_TITLE: &str = "--diff=x \"it's\" = −\n!7 é";

fn named_range(title: &str) -> Invocation {
    Invocation::Range {
        spec: RangeSpec::parse("a..b").unwrap(),
        repo: PathBuf::from("."),
        start: StartScreen::Files,
        range_of: RangeOf::MergeRequest {
            project: "g/p".to_owned(),
            iid: 13,
            names: Some(MergeRequestNames {
                title: title.to_owned(),
                source: "snooze".to_owned(),
                target: "main".to_owned(),
            }),
        },
    }
}

#[test]
fn mr_names_with_review_of_name_the_merge_request() {
    let title = "--mr-title=Snooze a reminder";
    let (source, target) = ("--mr-source=snooze", "--mr-target=main");
    let review_of = "--review-of=g/p!13";
    let wanted = Ok(named_range("Snooze a reminder"));
    assert_eq!(
        parsed(&["--diff=a..b", review_of, title, source, target]),
        wanted
    );
    assert_eq!(
        parsed(&[target, title, "--diff=a..b", source, review_of]),
        wanted
    );
}

#[test]
fn mr_names_without_review_of_partial_or_twice_are_refused() {
    let apart = Err(MR_NAMES_APART.to_owned());
    let title = "--mr-title=Snooze a reminder";
    let (source, target) = ("--mr-source=snooze", "--mr-target=main");
    let review_of = "--review-of=g/p!13";
    let partial: [&[&str]; 4] = [&[title], &[source], &[target, source], &[title, target]];
    for names in partial {
        let mut args = vec!["--diff=a..b", review_of];
        args.extend_from_slice(names);
        assert_eq!(parsed(&args), apart, "{names:?}");
    }
    let twice = ["--diff=a..b", review_of, title, source, target, source];
    assert_eq!(parsed(&twice), apart);
    assert_eq!(
        parsed(&["--diff=a..b", title, source, target]),
        Err(MR_NAMES_WITHOUT_REVIEW_OF.to_owned())
    );
    assert_eq!(
        parsed(&["--diff", review_of, title, source, target]),
        Err(REVIEW_OF_WITHOUT_RANGE.to_owned())
    );
    assert_eq!(
        parsed(&["--diff=a..b", review_of, title, "--help"]),
        Ok(Invocation::Help)
    );
    assert_eq!(
        parsed(&["--diff=a..b", title, title, "--help"]),
        Ok(Invocation::Help)
    );
    assert_eq!(
        MR_NAMES_APART,
        "give --mr-title, --mr-source and --mr-target together, each once"
    );
    assert_eq!(
        MR_NAMES_WITHOUT_REVIEW_OF,
        "--mr-title, --mr-source and --mr-target go with --review-of=<project>!<iid>"
    );
}

#[test]
fn window_and_review_of_refusals_come_before_the_mr_names_refusals() {
    assert_eq!(
        parsed(&["--diff", "--diff=a..b", "--review-of=g/p"]),
        Err(DIFF_TWICE.to_owned())
    );
    assert_eq!(
        parsed(&["--diff", "--review-of=g/p!1", "--mr-title=x"]),
        Err(REVIEW_OF_WITHOUT_RANGE.to_owned())
    );
    assert_eq!(
        parsed(&["--diff", "--diff=a..b", "--mr-title=x"]),
        Err(DIFF_TWICE.to_owned())
    );
    assert_eq!(
        parsed(&[
            "--diff=a..b",
            "--review-of=g/p!1",
            "--review-of=g/p!2",
            "--mr-title=x"
        ]),
        Err(REVIEW_OF_TWICE.to_owned())
    );
    assert_eq!(
        parsed(&["--diff", "--repo", "r", "--mr-title=x"]),
        Err(DIFF_WITH_REPO.to_owned())
    );
}

#[test]
fn mr_names_without_a_range_or_review_of_are_refused() {
    let names = ["--mr-title=x", "--mr-source=s", "--mr-target=t"];
    for window in [&[][..], &["--diff"][..], &["--mr"][..]] {
        let mut args = window.to_vec();
        args.extend_from_slice(&names);
        assert_eq!(
            parsed(&args),
            Err(MR_NAMES_WITHOUT_REVIEW_OF.to_owned()),
            "{window:?}"
        );
        args.pop();
        assert_eq!(parsed(&args), Err(MR_NAMES_APART.to_owned()), "{window:?}");
    }
}

#[test]
fn a_title_holding_quotes_equals_newlines_and_a_leading_dash_is_one_value() {
    let title = format!("--mr-title={NASTY_TITLE}");
    let args = [
        "--diff=a..b",
        "--review-of=g/p!13",
        &title,
        "--mr-source=snooze",
        "--mr-target=main",
    ];
    assert_eq!(parsed(&args), Ok(named_range(NASTY_TITLE)));
}

#[test]
fn review_of_without_names_names_no_names() {
    let Ok(Invocation::Range { range_of, .. }) = parsed(&["--diff=a..b", "--review-of=g/p!13"])
    else {
        panic!("not a range window");
    };
    let names_none = RangeOf::MergeRequest {
        project: "g/p".to_owned(),
        iid: 13,
        names: None,
    };
    assert_eq!(range_of, names_none);
}

#[test]
fn the_usage_names_the_mr_names() {
    let after_review_of = [
        "                    (the merge-request page passes it)\n",
        "  --mr-title=<text> --mr-source=<branch> --mr-target=<branch>\n",
        "                    with --review-of: the merge request's title and branches the window shows\n",
        "                    (the merge-request page passes them)\n",
    ]
    .concat();
    assert!(USAGE.contains(&after_review_of), "{USAGE}");
}

#[test]
fn the_last_project_flag_opens_the_last_project_alone() {
    for started_by in [StartedBy::Command, StartedBy::Launcher] {
        assert_eq!(
            parsed_by(&[LAST_PROJECT_FLAG], started_by),
            Ok(Invocation::LastProject)
        );
    }
    let refused = Err("give --last-project alone".to_owned());
    let others: [&[&str]; 4] = [&["--mr"], &["--diff"], &["--repo", "p"], &["--diff=!12"]];
    for other in others {
        let mut after = vec![LAST_PROJECT_FLAG];
        after.extend_from_slice(other);
        assert_eq!(parsed(&after), refused, "{after:?}");
        let mut before = other.to_vec();
        before.push(LAST_PROJECT_FLAG);
        assert_eq!(
            parsed_by(&before, StartedBy::Launcher),
            refused,
            "{before:?}"
        );
    }
    assert_eq!(
        parsed(&[LAST_PROJECT_FLAG, "--diff", "--help"]),
        Ok(Invocation::Help)
    );
    assert_eq!(
        parsed(&["--version", LAST_PROJECT_FLAG]),
        Ok(Invocation::Version)
    );
}

#[test]
fn a_process_serial_number_is_ignored() {
    assert_eq!(
        parsed_by(&["-psn_0_1234"], StartedBy::Launcher),
        Ok(Invocation::LastProject)
    );
    assert_eq!(
        parsed_by(&["-psn_0_1234"], StartedBy::Command),
        Ok(merge_in("."))
    );
    assert_eq!(
        parsed(&["--diff", "-psn_0_1"]),
        Ok(compare(StartScreen::Files))
    );
    assert_eq!(
        parsed(&["-psn_0_1", LAST_PROJECT_FLAG]),
        Ok(Invocation::LastProject)
    );
    assert_eq!(parsed(&["--repo", "-psn_0_1"]), Ok(merge_in("-psn_0_1")));
}

#[test]
fn arguments_win_over_the_launcher_variable() {
    let launched = |args: &[&str]| parsed_by(args, StartedBy::Launcher);
    assert_eq!(launched(&["--repo", "p"]), Ok(merge_in("p")));
    assert_eq!(launched(&["--diff"]), Ok(compare(StartScreen::Files)));
    assert_eq!(launched(&["--mr"]), Ok(compare(StartScreen::MergeRequests)));
    assert_eq!(launched(&["--diff=a...b"]), Ok(range("a...b", ".")));
    assert_eq!(launched(&["--help"]), Ok(Invocation::Help));
}

#[test]
fn the_ai_flag_is_an_unknown_argument() {
    let unknown = Err("unknown argument --ai".to_owned());
    let with_ai: [&[&str]; 3] = [
        &["--ai"],
        &["--diff", "--ai"],
        &["--diff=!12", "--unreviewed", "--ai"],
    ];
    for args in with_ai {
        assert_eq!(parsed(args), unknown, "{args:?}");
    }
}

#[test]
fn the_usage_names_last_project_and_no_ai() {
    assert!(USAGE.contains("       yamt --last-project\n"), "{USAGE}");
    let option = [
        "  --last-project    open the merge-request page of the last repository a yamt window opened; the desktop's app\n",
        "                    menu and the macOS Dock start yamt this way\n",
    ]
    .concat();
    assert!(USAGE.contains(&option), "{USAGE}");
    assert!(!USAGE.contains("--ai"), "{USAGE}");
    assert!(!USAGE.contains("YAMT_AI"), "{USAGE}");
}

#[test]
fn the_desktop_entry_starts_the_last_project() {
    let config: serde_json::Value =
        serde_json::from_str(include_str!("../../tauri.conf.json")).unwrap();
    assert_eq!(
        config["bundle"]["linux"]["deb"]["desktopTemplate"],
        "yamt.desktop"
    );
    let template: Vec<&str> = include_str!("../../yamt.desktop").lines().collect();
    let exec = ["Exec={{exec}} ", LAST_PROJECT_FLAG].concat();
    let wanted = [
        "[Desktop Entry]",
        "Categories={{categories}}",
        exec.as_str(),
        "StartupWMClass={{exec}}",
        "Icon={{icon}}",
        "Name={{name}}",
        "Terminal=false",
        "Type=Application",
    ];
    for line in wanted {
        assert!(template.contains(&line), "{line} in {template:?}");
    }
    assert!(
        !template.iter().any(|line| line.contains("MimeType")),
        "{template:?}"
    );
}

mod merge_request;
