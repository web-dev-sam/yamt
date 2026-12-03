use super::*;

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
