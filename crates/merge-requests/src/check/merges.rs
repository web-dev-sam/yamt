use std::panic::{self, AssertUnwindSafe};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use yamt_gitio::{MergeOutcome, Repo};

use super::{Failed, MergedPairs, Pair, PairedRow, Tally, send_if_changed};
use crate::conflict_count::conflict_count;
use crate::page::count;
use crate::readiness::Merged;
use crate::{CheckedRow, NotCountedReason};

const MERGE_TIMEOUT: Duration = Duration::from_secs(10);
pub(super) const MERGES_AT_ONCE: usize = 2;
pub(super) const MERGE_PHASE_LIMIT: Duration = Duration::from_secs(60);

/// Merges each distinct pair with `merge`, none started once `limit` has passed; remembers what it found and sends
/// its rows whose readiness changes. The rows of a failed merge, or of one not started, leave the check.
pub(super) fn merge_and_send(
    rows: &[PairedRow],
    merge: &(dyn Fn(&Pair) -> Result<Merged, Failed> + Sync),
    limit: Duration,
    memory: &mut MergedPairs,
    on_checked: &dyn Fn(CheckedRow),
    tally: &mut Tally,
) {
    let mut pairs: Vec<Pair> = Vec::new();
    for (_, pair) in rows {
        if !pairs.contains(pair) {
            pairs.push(pair.clone());
        }
    }
    let mut on_merged = |pair: &Pair, merged: Result<Merged, Failed>| match merged {
        Ok(merged) => {
            for (row, _) in rows.iter().filter(|(_, paired)| paired == pair) {
                tally.decided.insert(row.iid);
                send_if_changed(row, &merged, on_checked);
            }
            memory.outcomes.insert(pair.clone(), merged);
        }
        Err(failed) => {
            for (row, _) in rows.iter().filter(|(_, paired)| paired == pair) {
                tally.left.insert(row.iid, failed.why);
            }
            tally.summary.problem.get_or_insert(failed.problem);
        }
    };
    let started = merged_in_finishing_order(&pairs, limit, merge, &mut on_merged);
    for pair in pairs.iter().skip(started) {
        for (row, _) in rows.iter().filter(|(_, paired)| paired == pair) {
            tally.left.insert(row.iid, NotCountedReason::TooSlow);
        }
    }
    tally.summary.merges = count(started);
}

/// One pair's merge, and a conflict's count by the merge's own deadline; a timed-out merge is `TooSlow`, any other
/// failure `GitFailed`.
pub(super) fn merged(repo: &Repo, pair: &Pair) -> Result<Merged, Failed> {
    let started = Instant::now();
    let outcome = repo
        .merge_tree(&pair.target, &pair.source, MERGE_TIMEOUT)
        .map_err(|error| {
            let why = if let yamt_gitio::Error::Timeout { .. } = error {
                NotCountedReason::TooSlow
            } else {
                NotCountedReason::GitFailed
            };
            Failed {
                why,
                problem: error.to_string(),
            }
        })?;
    Ok(match outcome {
        MergeOutcome::Clean => Merged::Clean,
        MergeOutcome::Conflicts { stages } => Merged::Conflicts {
            count: conflict_count(repo, &stages, started + MERGE_TIMEOUT),
        },
    })
}

/// Runs `merge` on the pairs in order, `MERGES_AT_ONCE` at a time in scoped threads, none started once `limit` has
/// passed; each result goes to `on_merged` on the calling thread as it finishes. How many merges started: the first
/// ones of `pairs`.
pub(super) fn merged_in_finishing_order(
    pairs: &[Pair],
    limit: Duration,
    merge: &(dyn Fn(&Pair) -> Result<Merged, Failed> + Sync),
    on_merged: &mut dyn FnMut(&Pair, Result<Merged, Failed>),
) -> usize {
    let phase_start = Instant::now();
    let (sender, finished) = mpsc::channel();
    let mut waiting = pairs.iter();
    let mut started = 0;
    let mut running = 0;
    thread::scope(|scope| {
        loop {
            while running < MERGES_AT_ONCE && phase_start.elapsed() < limit {
                let Some(pair) = waiting.next() else { break };
                let sender = sender.clone();
                scope.spawn(move || {
                    let merged = panic::catch_unwind(AssertUnwindSafe(|| merge(pair)))
                        .unwrap_or_else(|_| Err(panicked()));
                    sender.send((pair, merged))
                });
                started += 1;
                running += 1;
            }
            if running == 0 {
                break;
            }
            let Ok((pair, merged)) = finished.recv() else {
                break;
            };
            running -= 1;
            on_merged(pair, merged);
        }
    });
    started
}

fn panicked() -> Failed {
    Failed {
        why: NotCountedReason::GitFailed,
        problem: "merge-tree panicked".to_owned(),
    }
}
