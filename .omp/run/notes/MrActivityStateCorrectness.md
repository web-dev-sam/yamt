# MrActivityStateCorrectness

Agent output (`agent://MrActivityStateCorrectness`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-31T21-12-25-171Z_01a2cdf2-6753-73bc-b30e-c504e70edacf/MrActivityStateCorrectness.md), collected 2026-12-31T23:36:10.802Z.

{
  "verdict": "pass",
  "checked": [
    "Range edges: timeline keeps at≥now−rangeMs, newest first, stable; each range kind tested at the exact start and 1 ms older; daysRange 0/1/365/366/2.5/NaN tested; fixture ±1 min edges pinned",
    "Stale answers, traced: refresh and Off bump the generation, which drops the reply (test fails if removed). A person change tags the cache with the username; loadsOf hides it at once and the next send empties it",
    "Prefix re-ask: rows the answer skipped get no load and are asked again (test pins [639,638]). The loop ends because Rust always answers a non-empty prefix (activity.rs:169). attempt never throws, so running cannot stick",
    "Loads keyed only by iid: findProject runs once per window, so the repository cannot change, as in the discussion queue. The cache carries the username, and a list refresh empties it through the viewReplaced chain (store test)",
    "Survivors: generation −1 and activity.ts:96/97 plus mergeRequestActivity.ts:95/171/196 are true equivalents (a). The #732 module-level ones are pinned by the range, round-trip, fixture-page, time and title tests",
    "Tests fail if broken: filter/range change, opened only on own row, first failed row, clear_filters keeps key; discussionWriters = old readRows; deviations accepted (reviewFrom, ActivityWhat, no loading kind)"
  ],
  "findings": [
    {
      "file": "frontend/src/mergeRequests/internal/activity.ts",
      "line": 47,
      "severity": "should",
      "rule_id": "VF7",
      "problem": "The survivor note says the broken-word tests pin DAYS_WORD, but none has text after `<n>d`. The `$`-anchor mutant survives: a stored \"7dx\" would read as 7 days instead of Off. Nothing gets harder as the app grows, because only storedActivity writes the key.",
      "fix": "Add `{ person: \"me\", range: \"7dx\" }` to a_broken_stored_choice_reads_as_off."
    },
    {
      "file": "frontend/src/ipc/fixtureMergeRequestActivity.ts",
      "line": 37,
      "severity": "should",
      "problem": "Ben's commits sit on !634, which is his own row. His only entry on another author's row (!620) is 400 days old, outside every range, so the fixture never shows the brief's case of ben's in-range work on someone else's merge request. Nothing gets harder beyond the window slice's screenshot coverage.",
      "fix": "Move BEN.commits to 633 (chiara's row) and update anna_and_ben_have_their_own_entries."
    },
    {
      "file": "frontend/src/ui/mergeRequestActivity.ts",
      "line": 229,
      "severity": "nit",
      "rule_id": "VF7",
      "problem": "The `before?.()`→`before()` survivor is labelled (c) wiring, but it is a null guard that is equivalent at its only caller (personViewOf always sets the hook first). Nothing gets harder.",
      "fix": "Relabel it as (a) equivalent in MrActivityState.survivors.txt, naming the order in createMergeRequests."
    }
  ]
}
