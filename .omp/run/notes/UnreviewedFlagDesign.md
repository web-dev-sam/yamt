# UnreviewedFlagDesign

Agent output (`agent://UnreviewedFlagDesign`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-02T21-01-30-430Z_01a2388f-fdbe-7633-94b9-2bd42c5fae5e/UnreviewedFlagDesign.md), collected 2026-12-02T22:31:06.659Z.

{
  "options": [
    {
      "name": "A — read-only Rust path: unreviewed_paths + lock-free lookup",
      "summary": "New yamt-reviewed::unreviewed_paths reads reviewed.json without the lock, writes nothing, and uses the same classifier as ReviewedStore::open, in Range::entries order (= RangeStart.files, the list view). merge-requests splits prepare_open into merge_request_changes (lookup + fetch + resolve, no lock by type) plus the lock check. src-tauri parses --diff=!<iid> [--unreviewed], data folder via dirs, window opened in-process. isReviewed becomes an exhaustive switch.",
      "visions": [
        2,
        3,
        4,
        5,
        1
      ],
      "cost": "3 build slices (~1,500 lines with tests [INFERENCE]) + verify; dirs becomes a direct dependency (already in the build through tauri); 2 plan rows"
    },
    {
      "name": "B — run the window's startup path headless",
      "summary": "Invocation::Unreviewed runs open_with_data_folder/manage_range_in without showing the window, then filters ReviewedStore::marks() with a Rust predicate. Breaks rule 3: the pair lock refuses when a window is open (range.rs:68-69), and ReviewedStore::open rewrites reviewed.json and sweeps texts/ (store.rs:163-186). Also needs a display, and tracing/toolkit output goes to stderr.",
      "visions": [
        5
      ],
      "cost": "~400 lines; fails rules 3 and 4"
    },
    {
      "name": "C — the reviewed rule only in Rust, sent to the window over IPC",
      "summary": "list_reviewed answers {file, mark, reviewed: bool} for every file, and TS isReviewed reads the bool. The window still needs mark (since view, icon, changedSinceReview), so the bool would be a second field derived from the first. It changes the IPC contract, bindings and the ipc sources for a one-line rule.",
      "visions": [
        2
      ],
      "cost": "A + ~400 lines across IPC, bindings and the window store"
    }
  ],
  "recommendation": "Option A. It is the only option that keeps rule 3 (no lock, no write) and rule 4 (only the reason on stderr; logs off by default) while listing the window's own array with its classifier. Rust has no not-reviewed predicate today (store.rs:52-64). The rule becomes one exhaustive match per language over the generated ReviewMark: a new variant breaks cargo build, then pnpm typecheck. The window open (owner said yes) is prepare_open + run_range in-process, pinned against the page's range_arguments.",
  "design_doc": "docs/slices/briefs/unreviewed-flag-design.md",
  "briefs_written": [
    "docs/slices/briefs/unreviewed-flag-marks.md",
    "docs/slices/briefs/unreviewed-flag-lookup.md",
    "docs/slices/briefs/unreviewed-flag-cli.md",
    "docs/slices/briefs/unreviewed-flag-verify.md"
  ],
  "slice_graph": "marks (crates/reviewed + rangeReviewed.ts) ∥ lookup (crates/merge-requests) → cli (src-tauri: both --diff=!<iid> modes; the window open is Change step 5 / Acceptance 'Window'; needs the orchestrator's root Cargo.toml dirs = \"7\" + Cargo.lock) → docs keeper → verify. The window is not its own slice: both modes parse in args.rs and dispatch in lib.rs, so a second src-tauri slice would edit the first's files or leave dead code that fails clippy -D warnings (design §3).",
  "open_questions": [
    "In bash and zsh, an unquoted `yamt --diff=!12` is rewritten by shell history before yamt sees it. Users must type '--diff=!12' (the --help shows the quotes). Should yamt also accept a form that needs no quotes?",
    "A merged or closed merge request is refused ('not an open merge request'), as the page cannot open it either. Should --unreviewed still list what was left unreviewed after the merge?",
    "`yamt --diff=!12` opens the window in the same process, so the terminal waits until it is closed, as `yamt --diff=a..b` does. The page instead starts a separate yamt. Is waiting what you want?"
  ]
}
