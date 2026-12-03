# UnreviewedFlagCliR1

Agent output (`agent://UnreviewedFlagCliR1`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-02T21-01-30-430Z_01a2388f-fdbe-7633-94b9-2bd42c5fae5e/UnreviewedFlagCliR1.md), collected 2026-12-03T10:15:32.424Z.

{
  "summary": "Fix round for #2623–#2630. No behaviour changed. The window flags moved to args/window.rs, so args.rs is 374 lines; the merge-request parse tests moved to args/tests/merge_request.rs. A crate-level #[cfg(test)] fake_gitlab.rs now holds FakeGitLab, MERGE_REQUEST_12 and a private in_this_repository, and the old copies are gone. The changed-since-mark test now marks 5f9d381..feature~1. A new CLI test holds PairLock on !12. Doc comments, AGENTS.md and ending_after_writing's match are fixed.",
  "files_changed": [
    "src-tauri/src/args.rs",
    "src-tauri/src/args/window.rs",
    "src-tauri/src/args/tests.rs",
    "src-tauri/src/args/tests/merge_request.rs",
    "src-tauri/src/lib.rs",
    "src-tauri/src/fake_gitlab.rs",
    "src-tauri/src/range/tests.rs",
    "src-tauri/src/merge_request_lookup/tests.rs",
    "src-tauri/src/unreviewed.rs",
    "src-tauri/src/unreviewed/tests.rs",
    "src-tauri/tests/cli.rs",
    "src-tauri/AGENTS.md"
  ],
  "tests_added": [
    {
      "name": "unreviewed::tests::a_file_changed_since_its_mark_is_listed_again (rewritten, #2623)",
      "proves": "Marks all of 5f9d381..feature~1 with !12's review, then lists the 9 paths literally. It also asserts the marked range holds the 7 changed paths and lacks data/big.txt and public/logo.png, so 7 of the 9 are listed only by ChangedSinceReview."
    },
    {
      "name": "tests/cli.rs unreviewed::unreviewed_prints_the_same_while_a_window_shows_the_merge_request (#2624)",
      "proves": "With PairLock held in <XDG_DATA_HOME>/yamt/range on !12's resolved range, `--mr=12 --unreviewed` exits 0 and prints the same UNMARKED_LINES as without a lock."
    }
  ],
  "smoke_evidence": [
    {
      "command": "cargo fmt --all --check",
      "observed": "no output, exit 0"
    },
    {
      "command": "cargo clippy --workspace --all-targets -- -D warnings",
      "observed": "Checking yamt-app v0.7.5 … Finished `dev` profile [unoptimized + debuginfo] target(s) in 13.53s (no warnings)"
    },
    {
      "command": "cargo test -p yamt-app",
      "observed": "test result: ok. 283 passed; 0 failed; 48 ignored (lib); test result: ok. 10 passed; 0 failed (tests/cli.rs); other targets 0 tests"
    },
    {
      "command": "just arch-check",
      "observed": "scripts/arch-check.sh\narch-check: ok"
    },
    {
      "command": "cargo test -p yamt-app --lib -- unreviewed:: args:: merge_request_lookup:: range::tests::merge_request_window",
      "observed": "test unreviewed::tests::a_file_changed_since_its_mark_is_listed_again ... ok; test result: ok. 65 passed; 0 failed"
    },
    {
      "command": "cargo test -p yamt-app --test cli",
      "observed": "test unreviewed::unreviewed_prints_the_same_while_a_window_shows_the_merge_request ... ok; test unreviewed::unreviewed_prints_the_files_not_marked_reviewed_one_per_line ... ok; test result: ok. 10 passed; 0 failed"
    },
    {
      "command": "fixture check (scripts/range-repo.sh): git diff --name-status 5f9d381 feature~1; git diff --name-status feature~1 feature",
      "observed": "5f9d381..feature~1: A config, A docs/current.md, R090 docs/keys.md, A docs/legacy.txt, A env/staging.env, D mockBoards.ts, M board.ts, A reminders.ts, A tools/{build,deploy,setup}, A vendor/ui. 9c1ba3f: T config, A data/big.txt, M docs/current.md, M docs/legacy.txt, M public/logo.png, M tools/*, M vendor/ui"
    },
    {
      "command": "wc -l src-tauri/src/args.rs src-tauri/src/args/window.rs src-tauri/src/args/tests.rs src-tauri/src/args/tests/merge_request.rs",
      "observed": "374 args.rs, 120 args/window.rs, 509 args/tests.rs, 220 args/tests/merge_request.rs"
    },
    {
      "command": "#2623 mutation by reasoning",
      "observed": "unreviewed_paths (crates/reviewed/src/store.rs:166-170) pushes a path on ChangedSinceReview or no mark. If that arm counted as Reviewed, the 7 paths the test proves were marked (config, docs/current.md, docs/legacy.txt, tools/*, vendor/ui) would drop out. Only [data/big.txt, public/logo.png] would remain, unequal to the asserted 9, so the test fails. Not run: store.rs is outside Owned."
    }
  ],
  "mutation": {
    "command": "just mutants HEAD → Found 17 mutants to test; 17 mutants tested in 4m: 10 caught, 7 unviable; no TypeScript changes",
    "survivors": []
  },
  "acceptance_not_run": [],
  "deviations_from_brief": [
    "#2625: moving only Window, merge_request_number and the flag constants left args.rs near 410 lines. So `invocation()` (Window → Invocation) and DIFF_WITH_REPO, used only there, also moved to args/window.rs. args/tests.rs imports DIFF_TWICE and DIFF_WITH_REPO from super::window.",
    "args.rs `Ai` doc said '`--ai` or `YAMT_AI`: accepted with every mode'. It now adds '(`--unreviewed` refuses the flag, not the variable)', the same error #2628 fixed in AGENTS.md.",
    "#2627: AGENTS.md now says what the moves changed. `args/window.rs` is named as the place of the `--diff=!`/`--mr=` parsing. The test list names args/tests/merge_request.rs and fake_gitlab.rs (FakeGitLab, MERGE_REQUEST_12) and the cli PairLock case. The edits were fixed-string perl substitutions on lines 1 and 9.",
    "#2626: fake_gitlab is `#[cfg(test)]` as the brief says, without the old item-level `#[cfg(unix)]`. It uses std::os::unix, as the old copy did, and the crate's tests already needed unix to compile.",
    "#2623: the constant was renamed from BEFORE_THE_PUSH to BEFORE_THE_LAST_COMMIT, because the range now starts at 5f9d381, not !12's base.",
    "Outside Owned: src-tauri/src/merge_request_lookup.rs:47 still declares `pub(crate) mod tests;`. Nothing outside it uses it any more, so it could become `mod tests;`."
  ],
  "open_risks": [
    {
      "location": "src-tauri/tests/cli.rs:223",
      "risk": "The test relies on PairLock locking across processes; the child does not inherit the lock fd (close-on-exec). [INFERENCE] A lock-taking regression would get exit 2. I reasoned this from range/tests' in-process Locked test and did not run it across processes."
    },
    {
      "location": "src-tauri/src/args/window.rs:86",
      "risk": "`invocation` moved with Window, so window.rs imports REVIEW_OF_WITHOUT_RANGE and MERGE_REQUEST_NAMES_ITSELF from args.rs. args and args::window import from each other, which Rust allows inside one module tree."
    }
  ]
}
