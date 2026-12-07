use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::thread;

use yamt_merge_core::LineCounts;

use super::merges::{MERGES_AT_ONCE, merged_in_finishing_order};
use super::*;
use crate::{BlockedReason, ConflictCount, Readiness};

/// Far above a thread's start-up, far below a test's patience.
const SLOW_MERGE: Duration = Duration::from_millis(150);
const QUICK_MERGE: Duration = Duration::from_millis(10);
/// Long enough to start two threads on a loaded runner, well below `SLOW_MERGE`.
const SHORT_LIMIT: Duration = Duration::from_millis(50);

fn oid(digit: char) -> Oid {
    Oid::parse(&digit.to_string().repeat(40)).unwrap()
}

fn pair(target: char, source: char) -> Pair {
    Pair {
        target: oid(target),
        source: oid(source),
    }
}

fn row(iid: u32, target_branch: &str, head: Option<char>) -> RowToCheck {
    RowToCheck {
        iid: MergeRequestIid(iid),
        target_branch: target_branch.to_owned(),
        head: head.map(oid),
        gitlab: GitLabMerge::read(Some("CHECKING"), false, false),
    }
}

/// A row GitLab calls conflicting.
fn conflicting_row(iid: u32) -> RowToCheck {
    RowToCheck {
        gitlab: GitLabMerge::read(Some("CONFLICT"), true, false),
        ..row(iid, "main", Some('a'))
    }
}

fn counted() -> ConflictCount {
    ConflictCount::Counted {
        lines: LineCounts {
            added: 1,
            deleted: 1,
            conflicting: 4,
        },
        paths: vec!["a.txt".to_owned()],
        more_paths: 0,
        not_text: 0,
    }
}

fn uncounted(iid: u32, why: NotCountedReason) -> CheckedRow {
    CheckedRow {
        iid: MergeRequestIid(iid),
        readiness: Readiness::Conflicts {
            also: Vec::new(),
            count: ConflictCount::NotCounted { why },
        },
    }
}

fn failed(why: NotCountedReason) -> Failed {
    Failed {
        why,
        problem: format!("{why:?}"),
    }
}

/// The pairs `on_merged` got, in its order, and how many merges started.
fn scheduled(
    pairs: &[Pair],
    limit: Duration,
    merge: &(dyn Fn(&Pair) -> Result<Merged, Failed> + Sync),
) -> (Vec<Pair>, usize) {
    let mut finished = Vec::new();
    let mut on_merged = |pair: &Pair, _: Result<Merged, Failed>| finished.push(pair.clone());
    let started = merged_in_finishing_order(pairs, limit, merge, &mut on_merged);
    (finished, started)
}

#[test]
fn a_summary_reads_as_its_counts_and_then_its_problem() {
    let summary = CheckSummary {
        rows: 9,
        merges: 5,
        fetched_refs: 1,
        remembered: 0,
        moving: 1,
        kept: 1,
        problem: None,
    };
    let words = "9 rows: 5 merges, 1 refs fetched, 0 remembered, 1 moving, 1 kept";
    assert_eq!(summary.to_string(), words);

    let stopped = CheckSummary {
        problem: Some("ls-remote: fatal: no such remote".to_owned()),
        ..summary
    };
    let with_problem = format!("{words}; ls-remote: fatal: no such remote");
    assert_eq!(stopped.to_string(), with_problem);
}

#[test]
fn merges_run_two_at_a_time_and_every_result_comes_back_with_its_pair() {
    let running = AtomicUsize::new(0);
    let most = AtomicUsize::new(0);
    let merge = |pair: &Pair| {
        let now = running.fetch_add(1, Ordering::SeqCst) + 1;
        most.fetch_max(now, Ordering::SeqCst);
        thread::sleep(QUICK_MERGE);
        running.fetch_sub(1, Ordering::SeqCst);
        Ok(outcome_of(pair))
    };
    let pairs = [
        pair('1', 'a'),
        pair('1', 'b'),
        pair('2', 'a'),
        pair('2', 'b'),
        pair('3', 'c'),
    ];
    let mut results = Vec::new();
    let mut on_merged = |pair: &Pair, merged| results.push((pair.clone(), merged));

    let started = merged_in_finishing_order(&pairs, MERGE_PHASE_LIMIT, &merge, &mut on_merged);

    assert_eq!((started, most.load(Ordering::SeqCst)), (5, MERGES_AT_ONCE));
    assert_eq!(results.len(), pairs.len());
    for pair in pairs {
        let merged = (pair.clone(), Ok(outcome_of(&pair)));
        assert!(results.contains(&merged), "{pair:?}: {results:?}");
    }
}

/// What the fake merges of the scheduler tests answer: a conflict for the source `a`.
fn outcome_of(pair: &Pair) -> Merged {
    if pair.source == oid('a') {
        Merged::Conflicts { count: counted() }
    } else {
        Merged::Clean
    }
}

#[test]
fn results_arrive_in_finishing_order_not_in_the_order_given() {
    let slow = pair('1', 'a');
    let merge = |pair: &Pair| {
        thread::sleep(if *pair == slow {
            SLOW_MERGE
        } else {
            QUICK_MERGE
        });
        Ok(Merged::Clean)
    };
    let pairs = [slow.clone(), pair('1', 'b'), pair('1', 'c')];

    let (finished, started) = scheduled(&pairs, MERGE_PHASE_LIMIT, &merge);

    assert_eq!(started, 3);
    assert_eq!(finished, [pair('1', 'b'), pair('1', 'c'), slow]);
}

#[test]
fn no_merge_starts_once_the_limit_has_passed() {
    let merge = |_: &Pair| {
        thread::sleep(SLOW_MERGE);
        Ok(Merged::Clean)
    };
    let pairs = [
        pair('1', 'a'),
        pair('1', 'b'),
        pair('1', 'c'),
        pair('1', 'd'),
    ];

    let (finished, started) = scheduled(&pairs, SHORT_LIMIT, &merge);
    assert_eq!((finished.len(), started), (2, 2));

    let (none, not_started) = scheduled(&pairs, Duration::ZERO, &merge);
    assert_eq!((none, not_started), (Vec::new(), 0));
}

#[test]
fn a_failed_merge_comes_back_as_its_error() {
    let merge = |_: &Pair| Err(failed(NotCountedReason::TooSlow));
    let mut results = Vec::new();
    let mut on_merged = |_: &Pair, merged| results.push(merged);

    merged_in_finishing_order(&[pair('1', 'a')], MERGE_PHASE_LIMIT, &merge, &mut on_merged);

    assert_eq!(results, [Err(failed(NotCountedReason::TooSlow))]);
}

#[test]
fn a_panicking_merge_comes_back_as_a_git_failure_and_the_others_still_finish() {
    let merge = |pair: &Pair| {
        assert_ne!(pair.source, oid('a'), "merge-tree blew up");
        Ok(Merged::Clean)
    };
    let mut results = Vec::new();
    let mut on_merged = |pair: &Pair, merged| results.push((pair.clone(), merged));
    let pairs = [pair('1', 'a'), pair('1', 'b')];

    let started = merged_in_finishing_order(&pairs, MERGE_PHASE_LIMIT, &merge, &mut on_merged);

    assert_eq!(started, 2);
    assert_eq!(results.len(), 2);
    let panicked = Failed {
        why: NotCountedReason::GitFailed,
        problem: "merge-tree panicked".to_owned(),
    };
    assert!(results.contains(&(pair('1', 'a'), Err(panicked))));
    assert!(results.contains(&(pair('1', 'b'), Ok(Merged::Clean))));
}

#[test]
fn each_target_is_asked_once_a_target_holding_a_colon_or_of_a_row_without_a_head_never() {
    let rows = [
        row(1, "main", Some('a')),
        row(2, "main:refs/heads/x", Some('b')),
        row(3, "develop", Some('c')),
        row(4, "main", Some('d')),
        row(5, "release", None),
    ];

    let patterns = remote_ref_patterns(&rows);

    assert_eq!(
        patterns,
        [
            "refs/heads/main",
            "refs/heads/develop",
            "refs/merge-requests/*/head"
        ]
    );
}

#[test]
fn a_row_without_a_head_or_with_a_target_holding_a_colon_leaves_with_its_commits_unknown() {
    let rows = [
        row(1, "main", Some('a')),
        row(2, "main:refs/heads/x", Some('b')),
        row(3, "main", None),
    ];
    let mut tally = Tally::default();

    leave_without_commits(&rows, &mut tally);

    let unknown = NotCountedReason::CommitsUnknown;
    let expected = HashMap::from([(MergeRequestIid(2), unknown), (MergeRequestIid(3), unknown)]);
    assert_eq!(tally.left, expected);
}

#[test]
fn a_row_is_paired_only_when_its_target_and_head_ref_are_advertised_and_the_head_ref_is_gitlab_s_head()
 {
    let rows = [
        row(1, "main", Some('a')),
        row(2, "main", Some('b')),
        row(3, "gone", Some('c')),
        row(4, "main", Some('d')),
        row(5, "main", None),
    ];
    let advertised = HashMap::from([
        (b"refs/heads/main".to_vec(), oid('1')),
        (b"refs/merge-requests/1/head".to_vec(), oid('a')),
        (b"refs/merge-requests/2/head".to_vec(), oid('e')),
        (b"refs/merge-requests/3/head".to_vec(), oid('c')),
        (b"refs/merge-requests/5/head".to_vec(), oid('f')),
    ]);
    let mut tally = Tally::default();

    let paired = paired_rows(&rows, &advertised, &mut tally);

    let paired: Vec<(u32, Pair)> = paired
        .into_iter()
        .map(|(row, pair)| (row.iid.0, pair))
        .collect();
    assert_eq!(paired, [(1, pair('1', 'a'))]);
    assert_eq!(tally.summary.moving, 1);
    let expected = HashMap::from([
        (MergeRequestIid(2), NotCountedReason::HeadMoved),
        (MergeRequestIid(3), NotCountedReason::CommitsUnknown),
        (MergeRequestIid(4), NotCountedReason::CommitsUnknown),
    ]);
    assert_eq!(tally.left, expected);
}

#[test]
fn only_missing_commits_are_fetched_each_by_its_ref_once() {
    let rows = [
        row(1, "main", Some('a')),
        row(2, "main", Some('b')),
        row(3, "develop", Some('a')),
    ];
    let paired: Vec<PairedRow> = vec![
        (&rows[0], pair('1', 'a')),
        (&rows[1], pair('1', 'b')),
        (&rows[2], pair('2', 'a')),
    ];
    let missing = HashSet::from([oid('1'), oid('a')]);

    let refspecs = refspecs_for(&paired, &missing);

    let expected = [
        "refs/heads/main",
        "refs/merge-requests/1/head",
        "refs/merge-requests/3/head",
    ];
    assert_eq!(refspecs, expected);
}

#[test]
fn after_a_failed_fetch_only_rows_whose_two_commits_are_local_stay_and_the_others_leave() {
    let rows = [
        row(1, "main", Some('a')),
        row(2, "develop", Some('b')),
        row(3, "main", Some('c')),
    ];
    let paired: Vec<PairedRow> = vec![
        (&rows[0], pair('1', 'a')),
        (&rows[1], pair('2', 'b')),
        (&rows[2], pair('1', 'c')),
    ];
    let missing = HashSet::from([oid('2'), oid('c')]);
    let mut tally = Tally::default();

    let local = with_local_commits(paired, &missing, &mut tally);

    let local: Vec<u32> = local.into_iter().map(|(row, _)| row.iid.0).collect();
    assert_eq!(local, [1]);
    let fetch_failed = NotCountedReason::FetchFailed;
    let expected = HashMap::from([
        (MergeRequestIid(2), fetch_failed),
        (MergeRequestIid(3), fetch_failed),
    ]);
    assert_eq!(tally.left, expected);
}

#[test]
fn a_row_is_sent_only_when_the_merge_changes_its_readiness_and_a_conflict_with_its_count() {
    let (sender, sent) = mpsc::channel();
    let on_checked = |row: CheckedRow| sender.send(row).unwrap();
    let ready = RowToCheck {
        gitlab: GitLabMerge::read(Some("MERGEABLE"), false, false),
        ..row(1, "main", Some('a'))
    };

    send_if_changed(&ready, &Merged::Clean, &on_checked);
    send_if_changed(&ready, &Merged::Conflicts { count: counted() }, &on_checked);

    let conflicts = Readiness::Conflicts {
        also: Vec::new(),
        count: counted(),
    };
    let expected = CheckedRow {
        iid: MergeRequestIid(1),
        readiness: conflicts,
    };
    assert_eq!(sent.try_iter().collect::<Vec<_>>(), [expected]);
}

/// `merge_and_send` with `limit` over three GitLab conflicts: rows 1 and 3 share the pair whose merge conflicts,
/// row 2's merge times out. The iids sent, the tally and the memory.
fn merge_phase(limit: Duration) -> (Vec<u32>, Tally, MergedPairs) {
    let rows = [conflicting_row(1), conflicting_row(2), conflicting_row(3)];
    let paired: Vec<PairedRow> = vec![
        (&rows[0], pair('1', 'a')),
        (&rows[1], pair('1', 'b')),
        (&rows[2], pair('1', 'a')),
    ];
    let merge = |pair: &Pair| {
        if pair.source == oid('a') {
            Ok(Merged::Conflicts { count: counted() })
        } else {
            Err(failed(NotCountedReason::TooSlow))
        }
    };
    let (sender, sent) = mpsc::channel();
    let on_checked = |row: CheckedRow| sender.send(row).unwrap();
    let mut memory = MergedPairs::default();
    let mut tally = Tally::default();

    merge_and_send(&paired, &merge, limit, &mut memory, &on_checked, &mut tally);

    let sent = sent.try_iter().map(|row| row.iid.0).collect();
    (sent, tally, memory)
}

#[test]
fn a_merged_pair_decides_its_rows_and_is_remembered_and_a_failed_one_s_rows_leave_with_its_reason()
{
    let (sent, tally, memory) = merge_phase(MERGE_PHASE_LIMIT);

    assert_eq!(sent, [1, 3]);
    let decided = HashSet::from([MergeRequestIid(1), MergeRequestIid(3)]);
    assert_eq!(tally.decided, decided);
    let too_slow = HashMap::from([(MergeRequestIid(2), NotCountedReason::TooSlow)]);
    assert_eq!(tally.left, too_slow);
    assert_eq!(tally.summary.problem.as_deref(), Some("TooSlow"));
    assert_eq!(tally.summary.merges, 2);
    let remembered = HashMap::from([(pair('1', 'a'), Merged::Conflicts { count: counted() })]);
    assert_eq!(memory.outcomes, remembered);
}

#[test]
fn the_rows_of_a_pair_not_started_before_the_limit_leave_too_slow() {
    let (sent, tally, memory) = merge_phase(Duration::ZERO);

    assert!(sent.is_empty(), "{sent:?}");
    let too_slow = [1, 2, 3].map(|iid| (MergeRequestIid(iid), NotCountedReason::TooSlow));
    assert_eq!(tally.left, HashMap::from(too_slow));
    assert_eq!((tally.summary.merges, tally.decided.len()), (0, 0));
    assert!(memory.outcomes.is_empty());
}

#[test]
fn only_the_rows_of_the_pairs_the_limit_kept_from_starting_leave_too_slow() {
    let rows = [conflicting_row(1), conflicting_row(2), conflicting_row(3)];
    let paired: Vec<PairedRow> = vec![
        (&rows[0], pair('1', 'a')),
        (&rows[1], pair('1', 'b')),
        (&rows[2], pair('1', 'c')),
    ];
    let merge = |_: &Pair| {
        thread::sleep(SLOW_MERGE);
        Ok(Merged::Clean)
    };
    let mut memory = MergedPairs::default();
    let mut tally = Tally::default();

    merge_and_send(
        &paired,
        &merge,
        SHORT_LIMIT,
        &mut memory,
        &|_| {},
        &mut tally,
    );

    let too_slow = HashMap::from([(MergeRequestIid(3), NotCountedReason::TooSlow)]);
    assert_eq!(tally.left, too_slow);
    let decided = HashSet::from([MergeRequestIid(1), MergeRequestIid(2)]);
    assert_eq!(tally.decided, decided);
}

#[test]
fn the_check_stops_on_a_git_older_than_2_38() {
    let old = require_merge_tree(GitVersion {
        major: 2,
        minor: 37,
    });
    let first = require_merge_tree(GitVersion {
        major: 2,
        minor: 38,
    });

    let expected = Failed {
        why: NotCountedReason::GitTooOld,
        problem: "git 2.37 cannot merge without a checkout (needs 2.38)".to_owned(),
    };
    assert_eq!(old, Err(expected));
    assert_eq!(first, Ok(()));
}

/// The sweep's rows: 1–3 GitLab conflicts, 4 a conflicting draft with discussions, 5 a row GitLab calls mergeable.
fn sweep_rows() -> Vec<RowToCheck> {
    let mergeable = RowToCheck {
        gitlab: GitLabMerge::read(Some("MERGEABLE"), false, false),
        ..row(5, "main", Some('a'))
    };
    let draft = RowToCheck {
        gitlab: GitLabMerge::read(Some("DISCUSSIONS_NOT_RESOLVED"), true, true),
        ..row(4, "main", Some('a'))
    };
    vec![
        conflicting_row(1),
        conflicting_row(2),
        conflicting_row(3),
        draft,
        mergeable,
    ]
}

#[test]
fn the_sweep_sends_each_undecided_gitlab_conflict_with_the_reason_it_left_with() {
    let reasons = [
        NotCountedReason::CommitsUnknown,
        NotCountedReason::HeadMoved,
        NotCountedReason::FetchFailed,
        NotCountedReason::GitFailed,
        NotCountedReason::TooSlow,
    ];
    for why in reasons {
        let left = HashMap::from([(MergeRequestIid(1), why)]);

        let swept = uncounted_rows(&sweep_rows(), &HashSet::new(), &left, None);

        assert_eq!(swept, [uncounted(1, why)], "{why:?}");
    }
}

#[test]
fn the_stop_s_reason_goes_to_the_rows_it_left_unexamined_and_a_reason_found_before_it_wins() {
    let stops = [
        NotCountedReason::GitTooOld,
        NotCountedReason::NoRemote,
        NotCountedReason::RemoteUnreachable,
        NotCountedReason::GitFailed,
    ];
    let left = HashMap::from([(MergeRequestIid(2), NotCountedReason::CommitsUnknown)]);
    for stop in stops {
        let swept = uncounted_rows(&sweep_rows(), &HashSet::new(), &left, Some(stop));

        let mut draft = uncounted(4, stop);
        draft.readiness = Readiness::Conflicts {
            also: vec![BlockedReason::Discussions, BlockedReason::Draft],
            count: ConflictCount::NotCounted { why: stop },
        };
        let expected = [
            uncounted(1, stop),
            uncounted(2, NotCountedReason::CommitsUnknown),
            uncounted(3, stop),
            draft,
        ];
        assert_eq!(swept, expected, "{stop:?}");
    }
}

#[test]
fn the_sweep_never_sends_a_decided_row_a_row_gitlab_does_not_call_conflicting_or_a_row_without_a_reason()
 {
    let left = HashMap::from([
        (MergeRequestIid(1), NotCountedReason::TooSlow),
        (MergeRequestIid(5), NotCountedReason::HeadMoved),
    ]);
    let decided = HashSet::from([MergeRequestIid(1), MergeRequestIid(3)]);

    let swept = uncounted_rows(&sweep_rows(), &decided, &left, None);
    assert_eq!(swept, []);

    let stopped = uncounted_rows(
        &sweep_rows(),
        &decided,
        &left,
        Some(NotCountedReason::NoRemote),
    );
    let iids: Vec<u32> = stopped.iter().map(|row| row.iid.0).collect();
    assert_eq!(iids, [2, 4]);
}
