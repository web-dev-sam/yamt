# Design brief — Dock / app-menu start opens the last project's merge requests; AI as a Settings switch

Request `docs/slices/request-mr-review-launch.md` part D (rules 1–6 and "To be measured"). Base: main `243c897c`.
Amends plan §2 #41 (no-argument start), #108 and #144 (`--ai`); proposed #210.

## Owned

`docs/slices/briefs/mr-launch-design.md` (the design) and `docs/slices/briefs/mr-launch-*.md` (one brief per slice of
the recommended option, plus `mr-launch-verify.md`). Read-only: everything else.

## Questions to answer, with measured facts (cite file:line or a command's output)

1. **Telling a Dock/menu start from a terminal start.** macOS: what a Dock/Finder launch passes (arguments, `-psn_`,
   working folder, environment, stdin). Linux: the desktop entry the deb and AppImage bundles install (`Exec` line,
   `tauri.conf.json` bundle config, whether a custom `.desktop` or `Exec` arguments are possible through Tauri's
   bundler), and what GNOME/KDE pinned launchers run. Prefer an explicit signal the bundle controls over guessing
   from the environment; a terminal `yamt` with no arguments must keep today's merge start (#41).
2. **The last project.** Which windows write it (merge, range, merge-request page that found its project), the
   repository root as the stored value, where (the app's data folder; `yamt-settings` or a new small file — one source
   of truth), two processes writing at once (last write wins is fine), a folder that is gone or no longer a repository.
3. **What opens.** `yamt --mr` inside the remembered folder today (compare window on its merge-request page, which
   looks for its repository in `START_FOLDER`): how a Dock start reaches the same with the remembered folder without a
   `chdir` hack if one exists; the no-project case: which existing screen says why (rule 3: a window always opens).
4. **The AI switch.** Settings' existing shape (`src-tauri/src/settings.rs`, the settings crate, the settings view,
   `set_agent`), the new field (off by default, older settings files read as off), every reader of `Ai` today
   (`args.rs`, `second_window.rs`, start script `data-ai`, `AiState`, the leftover sweep): the switch replaces the flag
   and `YAMT_AI` entirely (removed from parsing, help, README). Measure whether toggling can reach open windows
   cheaply; if not, windows opened afterwards get it and the switch's hint says so.
5. **Windows**: the same rule only where it comes free; say which.

## Output

Two or three options at file level with cost and risk, the recommended one, its slices with disjoint `Owned` globs
(Rust shell, settings, web Settings view; at most two implementers at once), each brief with Contract, Acceptance
(Rust tests for the start rule and the store; real-app check on Linux on a private display through `just app-session`
with a desktop-entry-style start) and Skills. IPC changes follow `skill://ipc-contract`; new risks proposed as RK rows.

## Skills

`skill://decision-record`, `skill://project-map`, `skill://ipc-contract`, `skill://risk-register`,
`skill://rust-conventions`.
