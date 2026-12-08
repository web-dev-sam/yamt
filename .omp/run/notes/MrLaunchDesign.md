# MrLaunchDesign

Agent output (`agent://MrLaunchDesign`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-08T10-48-16-838Z_01a25544-b8c6-745e-8a78-20f31eda65ef/MrLaunchDesign.md), collected 2026-12-08T11:23:13.379Z.

{
  "options": [
    {
      "name": "A — bundle start signal, last-project file, why in bar; AI switch read at start",
      "summary": "Linux desktop template runs `yamt --last-project` (deb and AppImage share it; AppImageLauncher keeps the argument). macOS Info.plist LSEnvironment sets YAMT_LAUNCHER (plus PATH). `<data_dir>/yamt/last-project` is written by merge/range/compare-with-project windows. A launcher start runs `run_compare(root, MergeRequests)`, otherwise `GitLabProject::None{why}` goes to the problem bar. `StoredSettings.ai` + set_ai replace --ai/YAMT_AI/pass-on.",
      "visions": [
        4,
        2,
        3,
        5,
        1
      ],
      "cost": "3 sequential slices: settings ≈200 lines, shell ≈700 (mostly call sites losing `ai`), web ≈600, plus `just bindings`. No new dependency. Adds 2 bundle files and 1 new command."
    },
    {
      "name": "B — guess the start from the environment; last project in settings.json",
      "summary": "A start with no arguments and no TTY (and cwd `/` on macOS) counts as a Dock start. `lastProject` goes in settings.json, written on every window start. The AI switch works as in A.",
      "visions": [
        5
      ],
      "cost": "About 10% less than A. Breaks rule 4: `git resolve` (README:110), IDE tasks and scripts start yamt without arguments or a TTY. No macOS variable is unique to Launch Services. It would rewrite a relocatable settings file on every start (#57)."
    },
    {
      "name": "C — A's start plus an AI switch that reaches open windows",
      "summary": "AiState gets Off↔On transitions (workspace plus leftover sweep under the lock, agent stop and checkout question on Off). RangeStore.ai becomes reactive, main.ts builds the agent lazily, and thread views and aiClose handle a switch mid-session. Every range window re-reads the switch on focus.",
      "visions": [
        2
      ],
      "cost": "About 2× A's shell and web work, ≈15 more files. Reopens #108's 'decided once' and the PM9 AI state owner. Covers new failure cases: an agent stopped mid-answer, a changed checkout."
    }
  ],
  "recommendation": "Option A. It is the only option with an explicit signal, so a terminal, `git resolve`, an IDE task or a second window never looks like a Dock start (rule 4). It has one store with one writer, and one stored AI switch read once per window start, which keeps #108's invariant. No dependency. Side effect: `yamt --mr` outside a GitLab repository now says why in the problem bar (one rule for 'page asked at start'). Proposed plan #210 and RK81–RK83 are in design §3.",
  "design_doc": "docs/slices/briefs/mr-launch-design.md",
  "briefs_written": [
    "docs/slices/briefs/mr-launch-settings.md",
    "docs/slices/briefs/mr-launch-shell.md",
    "docs/slices/briefs/mr-launch-web.md",
    "docs/slices/briefs/mr-launch-verify.md"
  ],
  "slice_graph": "Strictly sequential: settings (crates/settings) → shell (src-tauri, merge-requests crate, bundle files) → orchestrator (Cargo.lock if touched, `just bindings`) → web (frontend + app-session; starts only after board rows 1–2 land, since it shares ui/mergeRequests.ts, CompareApp.vue and RangeApp.vue) → verify (smoke pass after web; final pass after the docs keeper applies design §3.3). Settings and shell can run beside rows 1–2.",
  "open_questions": [
    "When a yamt window is already open, a Dock or pinned-entry click brings it forward. A second start while a compare window is open opens nothing (one compare window, #97). Should such a click always show the last project's merge requests? It costs a reopen handler and another window kind.",
    "On Linux a menu entry exists only with the .deb or an AppImage integrated by AppImageLauncher. An AppImage copied to ~/.local/bin (the README's first way) cannot be added to the app menu. Should yamt offer to add its menu entry itself?",
    "From the macOS Dock, yamt finds programs only in Homebrew's and the system's folders. A glab or AI command installed elsewhere (e.g. ~/.local/bin) shows 'not installed' there but works from a terminal. Accept this, or have Dock starts ask the login shell for PATH?"
  ]
}
