use super::*;

fn parsed(args: &[&str]) -> Result<Invocation, String> {
    parsed_with_variable(args, None)
}

fn parsed_with_variable(args: &[&str], ai_variable: Option<&str>) -> Result<Invocation, String> {
    parse(
        args.iter().map(OsString::from).collect(),
        ai_variable.map(OsStr::new),
    )
}

fn compare(ai: Ai, start: StartScreen) -> Invocation {
    Invocation::Compare { ai, start }
}

#[test]
fn no_arguments_merge_in_the_current_directory() {
    assert_eq!(
        parsed(&[]),
        Ok(Invocation::Merge {
            repo: PathBuf::from(".")
        })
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
    assert_eq!(
        parsed(&["--diff"]),
        Ok(compare(Ai::Off, StartScreen::Files))
    );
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
        ai: Ai::Off,
        start,
        range_of: RangeOf::SideNames,
    }
}

// A merge window that kept the flag would start an agent nobody can see.
#[test]
fn ai_is_accepted_with_every_mode_and_reaches_the_range_and_compare_windows() {
    let merge = Invocation::Merge {
        repo: PathBuf::from("p"),
    };
    assert_eq!(parsed(&["--ai", "--repo", "p"]), Ok(merge));
    assert_eq!(
        parsed(&["--diff", "--ai"]),
        Ok(compare(Ai::On, StartScreen::Files))
    );
    assert_eq!(
        parsed(&["--ai", "--diff"]),
        Ok(compare(Ai::On, StartScreen::Files))
    );
    assert_eq!(parsed(&["--ai", "--help"]), Ok(Invocation::Help));
    assert_eq!(parsed(&["--ai", "--version"]), Ok(Invocation::Version));
    let with_ai = Invocation::Range {
        spec: RangeSpec::parse("a...b").unwrap(),
        repo: PathBuf::from("."),
        ai: Ai::On,
        start: StartScreen::Files,
        range_of: RangeOf::SideNames,
    };
    assert_eq!(parsed(&["--diff=a...b", "--ai"]), Ok(with_ai));
    assert_eq!(parsed(&["--diff=a...b"]), Ok(range("a...b", ".")));
    assert!(USAGE.contains("  --ai              "), "{USAGE}");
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
    let on_the_page = Ok(compare(Ai::Off, StartScreen::MergeRequests));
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
        ai: Ai::Off,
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
        ai: Ai::Off,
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
fn yamt_ai_unset_empty_or_zero_is_off_and_any_other_value_on() {
    let cases = [
        (None, Ai::Off),
        (Some(""), Ai::Off),
        (Some("0"), Ai::Off),
        (Some("1"), Ai::On),
        (Some("yes"), Ai::On),
    ];
    for (variable, ai) in cases {
        assert_eq!(
            parsed_with_variable(&["--diff"], variable),
            Ok(compare(ai, StartScreen::Files)),
            "{variable:?}"
        );
    }
    assert!(USAGE.contains("  YAMT_AI=1         "), "{USAGE}");
}

#[test]
fn ai_flag_wins_over_yamt_ai_zero() {
    assert_eq!(
        parsed_with_variable(&["--diff", "--ai"], Some("0")),
        Ok(compare(Ai::On, StartScreen::Files))
    );
}

#[cfg(unix)]
#[test]
fn yamt_ai_that_is_not_utf8_is_on() {
    use std::os::unix::ffi::OsStrExt;
    let variable = OsStr::from_bytes(&[0xff]);
    assert_eq!(
        parse(vec![OsString::from("--diff")], Some(variable)),
        Ok(compare(Ai::On, StartScreen::Files))
    );
}

fn merge_request(iid: u32, repo: &str, ai: Ai, start: StartScreen) -> Invocation {
    Invocation::MergeRequest {
        iid: MergeRequestIid(iid),
        repo: PathBuf::from(repo),
        ai,
        start,
    }
}

fn unreviewed_of(iid: u32, repo: &str) -> Invocation {
    Invocation::Unreviewed {
        iid: MergeRequestIid(iid),
        repo: PathBuf::from(repo),
    }
}

#[test]
fn a_merge_request_number_opens_its_changes_window() {
    assert_eq!(
        parsed(&["--diff=!12"]),
        Ok(merge_request(12, ".", Ai::Off, StartScreen::Files))
    );
    assert_eq!(
        parsed(&["--repo", "p", "--diff=!7", "--mr", "--ai"]),
        Ok(merge_request(7, "p", Ai::On, StartScreen::MergeRequests))
    );
    assert_eq!(
        parsed_with_variable(&["--diff=!12"], Some("1")),
        Ok(merge_request(12, ".", Ai::On, StartScreen::Files))
    );
    assert_eq!(
        parsed(&["--diff=!4294967295"]),
        Ok(merge_request(u32::MAX, ".", Ai::Off, StartScreen::Files))
    );
}

#[test]
fn unreviewed_with_a_merge_request_number_prints_its_paths() {
    assert_eq!(
        parsed(&["--diff=!12", "--unreviewed"]),
        Ok(unreviewed_of(12, "."))
    );
    assert_eq!(
        parsed(&["--unreviewed", "--repo", "p", "--diff=!12"]),
        Ok(unreviewed_of(12, "p"))
    );
    assert_eq!(
        parsed_with_variable(&["--diff=!12", "--unreviewed"], Some("1")),
        Ok(unreviewed_of(12, "."))
    );
    assert_eq!(
        parsed(&["--diff=!12", "--unreviewed", "--help"]),
        Ok(Invocation::Help)
    );
}

#[test]
fn a_malformed_merge_request_number_is_refused() {
    for rest in ["", "0", "x", "-1", "12x", "4294967296"] {
        let flag = format!("--diff=!{rest}");
        let refused = Err(format!(
            "--diff=!{rest}: give a merge request number, such as --diff=!12"
        ));
        assert_eq!(parsed(&[&flag]), refused, "{flag}");
        assert_eq!(parsed(&[&flag, "--unreviewed"]), refused, "{flag}");
    }
}

#[test]
fn a_range_starting_with_a_bang_stays_a_range() {
    assert_eq!(parsed(&["--diff=!a..b"]), Ok(range("!a..b", ".")));
    assert_eq!(parsed(&["--diff=!a...b"]), Ok(range("!a...b", ".")));
}

#[test]
fn unreviewed_without_a_merge_request_is_refused() {
    let refused = Err("--unreviewed goes with --diff=!<iid> or --mr=<iid>".to_owned());
    let alone: [&[&str]; 5] = [
        &["--unreviewed"],
        &["--unreviewed", "--repo", "p"],
        &["--diff", "--unreviewed"],
        &["--unreviewed", "--diff=a..b"],
        &["--mr", "--unreviewed"],
    ];
    for args in alone {
        assert_eq!(parsed(args), refused, "{args:?}");
    }
}

#[test]
fn unreviewed_refuses_mr_and_ai_by_name() {
    assert_eq!(
        parsed(&["--diff=!12", "--unreviewed", "--mr"]),
        Err("--unreviewed opens no window and takes no --mr".to_owned())
    );
    assert_eq!(
        parsed(&["--ai", "--diff=!12", "--unreviewed"]),
        Err("--unreviewed opens no window and takes no --ai".to_owned())
    );
    assert_eq!(
        parsed(&["--mr=12", "--unreviewed", "--mr"]),
        Err("--unreviewed opens no window and takes no --mr".to_owned())
    );
}

#[test]
fn a_merge_request_number_takes_no_review_of_or_names() {
    let refused = Err(MERGE_REQUEST_NAMES_ITSELF.to_owned());
    let named: [&[&str]; 6] = [
        &["--review-of=g/p!12"],
        &["--review-of=g/p"],
        &["--mr-title=x"],
        &["--mr-source=s"],
        &["--mr-target=t"],
        &["--mr-title=x", "--mr-source=s", "--mr-target=t"],
    ];
    for flags in named {
        for mode in [&["--diff=!12"][..], &["--mr=12", "--unreviewed"]] {
            let mut args = mode.to_vec();
            args.extend_from_slice(flags);
            assert_eq!(parsed(&args), refused, "{args:?}");
        }
    }
    assert_eq!(
        MERGE_REQUEST_NAMES_ITSELF,
        "--diff=!<iid> and --mr=<iid> find their merge request's marks and name themselves: they take no \
         --review-of, --mr-title, --mr-source or --mr-target"
    );
}

#[test]
fn usage_names_the_merge_request_modes_quoted() {
    let lines = [
        "       yamt --diff=<a>...<b> [--repo <path>] [--mr]\n",
        "       yamt '--diff=!<iid>' [--repo <path>] [--mr]\n",
        "       yamt '--diff=!<iid>' --unreviewed [--repo <path>]\n",
        "       yamt --mr=<iid> [--unreviewed] [--repo <path>]\n",
    ]
    .concat();
    assert!(USAGE.contains(&lines), "{USAGE}");
    let paragraph = [
        "name git knows (branch, tag, commit id, HEAD~3); an empty side is HEAD.\n",
        "With --diff=!<iid>, opens merge request !<iid>'s changes as its merge-request page does: <iid> is its number in the\n",
        "GitLab project of the repository's remote. Quote it: an interactive shell reads !<number> as a history line.\n",
        "--mr=<iid> is the same without quotes.\n",
    ]
    .concat();
    assert!(USAGE.contains(&paragraph), "{USAGE}");
    let flags = [
        "  --diff=!<iid>     a merge request's changes window\n",
        "  --mr=<iid>        the same as --diff=!<iid>\n",
        "  --unreviewed      with --diff=!<iid>: print the paths of its files not marked Reviewed, one per line, in the\n",
        "                    list's order, and open no window\n",
    ]
    .concat();
    assert!(USAGE.contains(&flags), "{USAGE}");
}

#[test]
fn mr_with_a_number_is_the_merge_request_number_without_quotes() {
    let same: [(&[&str], &[&str]); 6] = [
        (&["--mr=12"], &["--diff=!12"]),
        (
            &["--mr=12", "--unreviewed"],
            &["--diff=!12", "--unreviewed"],
        ),
        (&["--mr=12", "--repo", "p"], &["--diff=!12", "--repo", "p"]),
        (
            &["--repo", "p", "--mr=12", "--unreviewed"],
            &["--repo", "p", "--diff=!12", "--unreviewed"],
        ),
        (&["--mr=12", "--mr"], &["--diff=!12", "--mr"]),
        (
            &["--mr", "--mr=12", "--ai"],
            &["--mr", "--diff=!12", "--ai"],
        ),
    ];
    for (mr, diff) in same {
        assert_eq!(parsed(mr), parsed(diff), "{mr:?}");
        assert!(parsed(mr).is_ok(), "{mr:?}");
    }
    assert_eq!(
        parsed(&["--mr=12", "--mr"]),
        Ok(merge_request(12, ".", Ai::Off, StartScreen::MergeRequests))
    );
}

#[test]
fn a_malformed_mr_number_is_refused() {
    for rest in ["", "0", "x", "!12", "-1", "4294967296"] {
        let flag = format!("--mr={rest}");
        let refused = Err(format!(
            "--mr={rest}: give a merge request number, such as --mr=12"
        ));
        assert_eq!(parsed(&[&flag]), refused, "{flag}");
    }
}

#[test]
fn one_merge_request_or_range_only() {
    let refused = Err(DIFF_TWICE.to_owned());
    let twice: [&[&str]; 8] = [
        &["--mr=12", "--mr=13"],
        &["--mr=12", "--diff=!12"],
        &["--diff=!12", "--mr=12"],
        &["--mr=12", "--diff=a..b"],
        &["--diff=a..b", "--mr=12"],
        &["--mr=12", "--diff"],
        &["--diff", "--mr=12"],
        &["--diff=!12", "--diff=!13"],
    ];
    for args in twice {
        assert_eq!(parsed(args), refused, "{args:?}");
    }
    assert_eq!(parsed(&["--diff=!12", "--diff"]), refused);
    assert_eq!(parsed(&["--diff", "--diff=!12"]), refused);
    assert_eq!(parsed(&["--diff=a..b", "--diff=!12"]), refused);
}
