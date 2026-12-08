# Dock / app-menu start opens the last project's merge requests; AI as a Settings switch — design

Request: `docs/slices/request-mr-review-launch.md` part D (rules 1–6, "To be measured", Acceptance D). Design brief:
`docs/slices/briefs/mr-launch-design-brief.md`. Proposed plan §2 #210 (amends #41's no-argument start, #108, #113, #130,
#144, #167's `YAMT_AI`). Designer: `MrLaunchDesign`, 2026-12-08, base `d9b50538`. Recommended: option A, slices
`mr-launch-settings.md` → `mr-launch-shell.md` → (orchestrator: `Cargo.lock` if touched, `just bindings`) →
`mr-launch-web.md` → `mr-launch-verify.md`.

Measurement note: this designer had no shell. Every fact below is read from the tree, the cargo registry, the
installed tool's manifest or a primary web source, each cited; what only a run can show is marked `[INFERENCE]` and is a
numbered step of `mr-launch-verify.md` (§6 lists them).

## 1. What exists (facts, sourced)

### 1.1 How yamt starts today

| question | answer | source |
| --- | --- | --- |
| A start without arguments | `Invocation::Merge { repo: "." }`: the merge in the current folder; nothing to merge → a line on stderr, exit 0, **no window**; not a repository → exit 2, no window | `src-tauri/src/args/window.rs:116-118`, `args.rs:64`; `outcome.rs:48-62`; `src-tauri/tests/cli.rs:70-76` |
| An unknown argument | refused: `unknown argument <arg>`, the usage, exit 2 | `args.rs:308`; `lib.rs:94` |
| `yamt --mr` | `Window::Merge` + `--mr` → `Window::Compare`; `Invocation::Compare { ai, start: MergeRequests }`; the compare window looks for its project in `START_FOLDER` (`.`) through `from_start_dir` | `args/window.rs:72-77, 102`; `lib.rs:74-76, 115-119` |
| The compare window's folder | already a parameter: `run_compare(folder, ai, start)` → `open_compare` → `merge_requests::manage(app, folder, app_folder, ai)` → `gitlab_repository(folder)`. Nothing else in the compare window reads the current folder (tabs live in the data folder) | `window.rs:75-102`; `merge_requests.rs:81-91`; `compare.rs` `manage_store_in(app, app_folder)` |
| What the page does without a project at `--mr` | `openAtStart` shows the page only for `found`; with `none` the window silently stays on its files (an empty compare tab) — nothing says why | `frontend/src/ui/startScreen.ts:14-22` |
| What "no project" is | `GitLabProject = None \| Found { repository }` in `yamt-merge-requests`; `gitlab_repository(folder)` is `None` for no repository, unreadable remotes, or no remote on a GitLab host (each only logged) | `crates/merge-requests/src/lib.rs:92-103`; `detect.rs:28-52` |
| The terminal's words for it | "`<folder>` is not in a git repository with a remote on a GitLab server" | `src-tauri/src/merge_request_lookup.rs:8-15` |
| yamt's data folder | `dirs::data_dir()/yamt` (`yamt_folder()`), no window needed (#206); range locks, reviewed marks, compare tabs live there | `window.rs:125-135`; plan §2 #206 |
| The settings file | `<config_dir>/yamt/settings.json` (or the file `settings-location` names), not the data folder | `crates/settings/src/places.rs:8-30` |
| Second windows | started by `second_window::spawn` with arguments always (`--diff=… --repo … --review-of=…`, or `--repo <root>`), cwd = the root, the environment inherited | `second_window.rs:26-64` |
| One compare window at a time | the compare window takes an OS lock on `<data_dir>/yamt/compare/` before it opens (plan §2 #97); a second one ends with "another yamt --diff window is open", exit 2, **no window**. A launcher start is a compare window, so it opens nothing while another compare window (an earlier launcher start included) is open | `crates/compare/src/files.rs:27-44`; `crates/compare/src/lib.rs:116-121`; `src-tauri/src/compare.rs:21-28`; `window.rs:111-116` |

### 1.2 Telling a Dock / menu start from a terminal start

| question | answer | source |
| --- | --- | --- |
| Linux desktop entry the bundler writes | `usr/share/applications/yamt.desktop` from the template `Exec={{exec}}{{exec_arg}}`, `StartupWMClass={{exec}}`, `Terminal=false`; `exec` = the main binary (`yamt`), `exec_arg` = `""` without deep links or file associations (yamt has neither). So today `Exec=yamt`: a menu start is indistinguishable from a terminal `yamt` | tauri-bundler at tag `tauri-cli-v2.13.0`, `crates/tauri-bundler/src/bundle/linux/freedesktop/main.desktop` and `freedesktop/mod.rs` `generate_desktop_file`; `src-tauri/tauri.conf.json:19-38` |
| The installed bundler | `cargo tauri` = tauri-cli 2.13.0 | `~/.cargo/.crates.toml:16`; `justfile:97-98` |
| A custom desktop entry | `bundle.linux.deb.desktopTemplate`: "Path to a custom desktop file Handlebars template. Available variables: `categories`, `comment`, `exec`, `icon` and `name`" | `tauri-utils-2.10.1/src/config.rs:363-367` (the locked tauri-utils, `Cargo.lock:3506-3507`) |
| Does the AppImage use it | yes: the AppImage bundler builds its AppDir from `debian::generate_data(&settings, …, &settings.deb().desktop_template)` and links `usr/share/applications/yamt.desktop` as the AppDir's entry | tauri-bundler `tauri-cli-v2.13.0` `bundle/linux/appimage/linuxdeploy.rs` (`bundle_project`) |
| AppImage menu integration keeps arguments | AppImageLauncher (libappimage) rewrites only the program: `execValue[0] = appImagePath`, every argument kept; README tells AppImage users to integrate with AppImageLauncher | libappimage `src/libappimage/desktop_integration/integrator/DesktopEntryEditor.cpp` `setExecPaths`; `README.md:36-43` |
| GNOME / KDE pinned entries | a pinned favourite / task-manager launcher is the desktop entry itself, so it runs the same `Exec` line `[INFERENCE: GNOME favourites are desktop-file ids, KDE pins `applications:<id>.desktop`]`; a running window maps to the entry by `StartupWMClass=yamt` `[INFERENCE — verify step G measures WM_CLASS]` | — |
| macOS Dock / Finder arguments | recent macOS passes no `-psn_…` from Finder/Dock; a start through Gatekeeper's "downloaded from the internet → Open" dialog still passes `-psn_0_<n>`, which yamt refuses today as an unknown argument | Stack Overflow 52687788 (question text and environ listing); clap issue #1608 |
| macOS Dock environment | launchd's: no `TERM`, `PWD`, `SHLVL`; `PATH=/usr/local/sbin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin` (no `/opt/homebrew/bin`); no variable is unique to a Launch Services start. glab is found only on `PATH` | Stack Overflow 52687788; `crates/gitio/src/program.rs:4-11` |
| A signal the macOS bundle controls | `LSEnvironment` in `Info.plist`: environment variables Launch Services sets before it starts the app (Dock, Finder, Spotlight, `open`), not set when the binary is run directly | Apple, "LSEnvironment" (bundleresources/information-property-list/lsenvironment) |
| Can the bundle add it | Tauri merges `Info.plist` "in the same directory as the Tauri configuration file" (or `bundle.macOS.infoPlist`) into the generated one | `tauri-utils-2.10.1/src/config.rs:665-669` |
| How the terminal reaches the macOS binary | a symlink `/usr/local/bin/yamt → /Applications/yamt.app/Contents/MacOS/yamt`: a direct run, so no `LSEnvironment` | `README.md:57-61` |
| Starts without arguments that are not a Dock | the README's `git config alias.resolve '!yamt'` (`git resolve`), IDE tasks, scripts: no arguments, often no TTY | `README.md:107-112`; owner's VS Code task (plan §2 #144) |
| Windows | the NSIS Start-menu shortcut has no argument option short of a full installer template or a post-install hook re-creating the shortcut; nothing comes free | `tauri-utils-2.10.1/src/config.rs:850-920` (`template`, `start_menu_folder`, hooks) |

### 1.3 The AI flag today (every reader)

| reader | what it does | source |
| --- | --- | --- |
| `args.rs` | `Ai { Off, On }`; `--ai` sets `ai_flag`; `YAMT_AI` read by `ai_from_variable` (unset/empty/`0` off); `Invocation::{Compare, Range, MergeRequest}` carry `ai`; `--unreviewed` refuses the flag, not the variable; USAGE lines for both | `args.rs:38-39, 45, 98-104, 233-239, 281, 329-334, 350-358`; `args/window.rs:86-120` |
| `lib.rs` | `AI_VAR = "YAMT_AI"`, read once, handed to `parse` | `lib.rs:49, 55-59` |
| `window.rs` | `WindowKind::Range { ai, start }`; `run_compare(folder, ai, start)` passes `ai` to `merge_requests::manage` | `window.rs:51-55, 75-102` |
| `start_script.rs` | `data-ai="on"` only for `Range { ai: On }` | `start_script.rs:8-14` |
| `range.rs` | `run_merge_request`/`run_range`/`manage_range_in` pass `ai` to `ai::manage` and `merge_requests::manage` | `range.rs:62-146` (134-135) |
| `ai.rs` | `AiState = Off \| On(Workspace)` managed once at start; with `On` the own-pair leftover removal and the sweep of other pairs run at start | `ai.rs:20-24, 43-71` |
| `merge_requests.rs` + `second_window.rs` | `MergeRequestState.ai`; "Show Diff" adds `--ai` to the second yamt only when `On` (#144) | `merge_requests.rs:68-91, 115-125`; `second_window.rs:45-60` |
| frontend | `main.ts` builds the agent source and client only under `data-ai` (once, at start); `RangeStore.ai` is `readonly`; `AgentSettings` shows only with it; words name `--ai`: `AiOff` "the AI is off; start yamt with --ai to use it.", `AI_ANSWER_TEXT` "…start yamt with --ai to see it" | `frontend/src/main.ts:76-83`; `ui/rangeStore.ts:43, 63`; `ui/RangeApp.vue:205-208`; `ui/problemText.ts:62`; `ui/rangeThreadText.ts:22` |
| app-session | `start-app --ai` passes `--ai` to the binary | `frontend/scripts/app-session/startArgs.ts:239-248, 277`; `args.ts:22` |
| docs | README usage and AI paragraph; architecture §3.5 "Start options"; ipc-contract command list | `README.md:76, 94`; `docs/architecture.md:520-536, 655, 828` |

### 1.4 Settings today

| question | answer | source |
| --- | --- | --- |
| Shape | `StoredSettings { theme, antialiasing, keys, languageServers, agent, discussionDetails }`; one serde for the file and the IPC; no `serde(default)` on the struct (specta would export optional fields) | `crates/settings/src/lib.rs:95-115` |
| A two-or-three-value switch, end to end | `DiscussionDetails` (`#[default] Full`, `name()` = serde spelling), file key written only when not the default, a missing key reads as the default, an unknown value `Broken` and nothing written; `set_discussion_details` = `change(…)`; command `settings::set_discussion_details`; seam `setDiscussionDetails` in `ChunkSource.ts`, `tauri.ts`, `fixtureSettings.ts`; `ui/settings.ts` `SettingsInUse` + `sameStored` (`rest satisfies Record<string, never>` forces every field); view `MergeRequestDiscussionSetting.vue` (`ChoiceButtons`) in the compare and range roots' `SettingsView` slot only | `lib.rs:70-91, 216-224, 324-335`; `file.rs:59-62, 107-119, 131-141`; `src-tauri/src/settings.rs:185-199`; `commands.rs:39`; `frontend/src/ui/settings.ts:155-171`; `MergeRequestDiscussionSetting.vue`; `CompareApp.vue:93-95`; `RangeApp.vue:205-208` |
| When a window reads the file | once at its start for theme and antialiasing (`start_settings` in `open_and_wait`, defaults on any problem), and again by the page whenever the window gets focus | `window.rs:137-167`; `SettingsView.vue:124` |
| How a change is written | re-read, one entry changed, written through `<file>.<pid>.tmp` and a rename (symlinks kept) | `file.rs:157-178` |

### 1.5 Can a toggle reach open windows cheaply? (brief question 4)

No, for the one window it matters to. A range window decides its AI once: Rust manages `Mutex<AiState>` with a
`Workspace` on its pair and runs the leftover sweep at start (`ai.rs:43-71`); the page builds its agent source and
client once from `data-ai` (`main.ts:76-83`) and `RangeStore.ai` is `readonly` (`rangeStore.ts:63`). Turning it on
live needs an `Off → On` transition with the sweep under the lock, a reactive `ai` in the store and every thread view;
turning it off live has to stop a running agent mid-answer and ask about a changed checkout (`aiClose`). That is option
C below. The compare window needs nothing live: with the switch read by every window at its own start, the changes
windows an open merge-request page starts afterwards read it themselves. So: **windows opened after the change get it;
open range windows keep theirs; the switch's hint says so.**

## 2. Options

### Option A — a signal the bundle sets, a last-project file, the compare window says why; the AI switch read once per window start (recommended)

**Data first.**

- Rust, `src-tauri/src/args.rs`: `Invocation::LastProject` (new variant); `pub(crate) enum StartedBy { Command,
  Launcher }` — the second argument of `parse` instead of `ai_variable`; `LAST_PROJECT_FLAG = "--last-project"`;
  `Ai` and every `ai` field deleted from `Invocation`.
- Rust, `yamt-settings`: `pub enum Ai { #[default] Off, On }` (serde `off`/`on`, file key `ai`, written only when `On`);
  `StoredSettings.ai`; `set_ai`; `last_project.rs`: `remember_project(folder, root)` / `last_project(folder)` over one
  file `<data_dir>/yamt/last-project` holding one absolute root and a newline.
- Rust, `src-tauri/src/merge_requests/project.rs` (new; shell-owned IPC types, as `ResolveReply` is): `GitLabProject = None { why:
  NoProject } | Found { repository }` (moved from the crate), `NoProject = NotRemembered | FolderGone { folder } |
  NotOnGitLab { folder }`; `MergeRequestState.gitlab: Result<GitLabRepository, NoProject>`; `MergeRequestState.ai`
  deleted.
- Bundle: `src-tauri/yamt.desktop` (the template, `Exec={{exec}} --last-project`) named by
  `bundle.linux.deb.desktopTemplate`; `src-tauri/Info.plist` with `LSEnvironment { YAMT_LAUNCHER = 1, PATH = Homebrew's
  and the system's folders }`.
- Web: `GitLabProject` none gains `why`; the merge-request slice's project state `{ kind: "looking" } | GitLabProject`;
  `Problem` gains `{ action: "openMergeRequests"; why: NoProject }`; `SettingsInUse.ai`; `SettingsSource.setAi`.

**The start rule** (pure, in `args::parse`): `--help`/`--version` win; an argument starting `-psn_` is skipped
everywhere (a process serial number, never a yamt argument); `--last-project` alone → `LastProject` (with anything
else: refused); no arguments left and `StartedBy::Launcher` → `LastProject`; no arguments and `Command` → today's
`Merge { "." }` (rule 4); `--ai` → `unknown argument --ai` (rule 6). `lib.rs` reads `YAMT_LAUNCHER` once (set and not
empty → `Launcher`). On Linux the desktop entry passes the flag; on macOS Launch Services sets the variable and passes
no arguments; a terminal, `git resolve`, an IDE task and every second window pass neither (second windows always pass
arguments, so an inherited variable changes nothing).

**What opens.** `LastProject` → `last_project::launcher_folder(...)`: the remembered root if it is a folder → exactly
`run_compare(Ok(root), StartScreen::MergeRequests)` — what `yamt --mr` inside that folder runs, with the folder handed
in instead of `START_FOLDER` (no `chdir`); otherwise `run_compare(Err(why), MergeRequests)`. In the window
`find_gitlab_project` answers `none { why }`; `openAtStart`, asked for the page, reports
`{ action: "openMergeRequests", why }` to the window's problem bar instead of falling back silently. The screen: the
compare window on its files, the bar on top saying why (the closest existing screen: what `yamt --mr` shows outside a
GitLab repository, plus the bar every window already uses to say what could not be done).

**Who remembers.** One writer function, `last_project::remember(yamt_folder, root)` (src-tauri), which logs a failure
and never stops a window, calling `yamt_settings::remember_project`. Three call sites, each where its window learns its
root: `lib.rs` `merge` (the merge window, `session.root()`), `range.rs` `manage_range_in` (`range.root()`), and
`compare.rs` `manage_compare_in` (the compare window's `manage`, moved out of `window.rs` `open_compare` so a mock app
can test it) with the root `merge_requests::manage` now returns (only when it found a GitLab project). A root that is
not UTF-8 is not remembered (logged). Two processes: each writes its own
`last-project.<pid>.tmp` and renames; the rename is atomic, the last one wins (§1.4).

**The AI switch.** `open_with_data_folder` reads the settings once after building the app (`start_settings`, moved
there from `open_and_wait`) and hands `stored.ai` to `manage` and `stored` to `open_and_wait`; `start_script(theme, kind,
ai)` sets `data-ai` only for a range window with `Ai::On`. So the range window's `AiState` and its page's agent come from
one read (decided once, #108's invariant kept). `second_window` drops `--ai`; `merge_requests::manage` takes no `ai`.
`set_ai(current, ai)` is the one new command. The view: `ui/AiSetting.vue` ("AI agent", Off/On through `ChoiceButtons`,
hint "Takes effect in windows opened from now on: …") in the compare and range roots' `SettingsView` slot, as "Discussion
details" is (the merge window has no merge-request page and no range, so the switch changes nothing there).
`AgentSettings` stays the range window's, shown while that window's AI is on (#113).

**Files** (≈ 50, three slices, §4): `crates/settings/**` (6); `src-tauri/src/{args.rs, args/*, lib.rs, window.rs,
start_script.rs, range.rs, ai.rs, merge_requests.rs, second_window.rs, settings.rs, commands.rs, last_project.rs (new)}`
and their tests, `src-tauri/tests/cli.rs`, `src-tauri/tauri.conf.json`, `src-tauri/yamt.desktop` (new),
`src-tauri/Info.plist` (new), `crates/merge-requests/src/{lib.rs, detect.rs}`, `crates/merge-requests/tests/detect.rs`;
`frontend/src/ipc/{ChunkSource.ts, tauri.ts, fixtureSettings.ts, domain.ts, index.ts, fixtureMergeRequests.ts}`,
`frontend/src/ui/{settings.ts, settingsStore.ts, store.ts, compareStore.ts, rangeStore.ts, startScreen.ts,
mergeRequests.ts, problem.ts, problemText.ts, aiText.ts, rangeThreadText.ts, AiSetting.vue (new), CompareApp.vue,
RangeApp.vue}` and tests, `frontend/scripts/app-session/{args.ts, startArgs.ts, start.ts}` and tests.

**Risks.** (1) The custom template drifts from Tauri's default entry (icon, `StartupWMClass`) — the template copies
tauri-cli 2.13.0's default line for line, a Rust test pins `Exec` and the config key, verify step G builds the deb and
the AppImage and reads both entries. (2) `LSEnvironment` is read by Launch Services when it registers the app; a stale
registration ignores a change `[INFERENCE]` — a fresh install registers anew; owner check on macOS. (3) A hard-coded
`PATH` on macOS misses programs outside Homebrew and the system folders (open question 3). (4) `yamt --mr` outside a
GitLab repository now shows a problem bar (was: silent) — intended (one rule for the page asked at start).
(5) `GitLabProject` moves crates: every consumer of `{ kind: "none" }` changes once (fixtures, tests; §1.1).
(6) A launcher start while a compare window is open opens nothing (the tabs' lock, §1.1) — kept as today's `yamt --diff`
rule; the systems usually activate the running yamt instead `[INFERENCE]` (open question 1).

**Tests.** Start rule (args): `no_arguments_merge_unless_launch_services_started_yamt`,
`the_last_project_flag_opens_the_last_project_alone`, `a_process_serial_number_is_ignored`,
`the_ai_flag_is_an_unknown_argument`, `arguments_win_over_the_launcher_variable`. Store (settings):
`nothing_is_remembered_before_the_first_window`, `the_last_root_written_is_the_one_read`,
`a_relative_or_empty_line_is_broken`, `a_file_without_ai_reads_as_off_and_off_is_not_written`,
`ai_on_is_written_and_read_back`, `an_unknown_ai_value_is_broken_and_nothing_is_written`. Shell:
`a_launcher_start_opens_the_remembered_folder_or_says_why`, `a_folder_without_a_gitlab_remote_answers_why`,
`a_compare_window_remembers_only_a_found_project`, `a_range_window_remembers_its_root`,
`show_diff_passes_no_ai_flag`, `the_desktop_entry_starts_the_last_project`,
`the_macos_bundle_marks_a_launch_services_start`, CLI `the_ai_flag_exits_two_as_unknown`. Web: start screen reports why,
problem words, `setAi` through every source, the switch view; app-session parsing. Real app on Linux (verify).

**Visions.** 4 (`StartedBy`, `Invocation::LastProject`, `NoProject` and `Ai` as sum types; no bool bag), 2 (one
writer of the last project, one settings read per window start for theme and AI, one switch instead of flag + variable
+ pass-on), 3 (the desktop entry and the plist pinned by tests), 5 (no new crate, no dependency, no new screen), 1.

**Cost.** Settings ≈ 200 changed lines (incl. tests); shell ≈ 700 (most of it test call sites losing `ai`); web ≈ 600.
Three implementer runs in sequence plus `just bindings`; no new dependency.

### Option B — guess the start from the environment; the last project in `settings.json`

**Data.** No bundle files. `parse(args, environment: StartEnvironment { stdin_is_terminal, current_folder_is_root,
parent_is_launchd })`; a Dock/menu start = no arguments and no terminal (macOS also: cwd `/`). `StoredSettings.
lastProject: Option<String>`, written through `yamt_settings::change` by every window at start. AI as in A.

**Files.** As A minus `yamt.desktop`, `Info.plist`, `last_project.rs`; plus a TTY probe (`std::io::IsTerminal`).

**Risks.** Rule 4 broken by design: `git resolve` (`README.md:110`), the owner's VS Code task (#144) and scripts start
yamt without arguments and without a terminal, and would open the last project instead of the merge. No variable is
unique to a Launch Services start (§1.2), so macOS stays a guess. The last project in `settings.json` puts a
machine-local path in a file users relocate and share (`relocate`, #57), contradicts rule 1 ("the app's data folder"),
and makes every window start rewrite the settings file (#57: a read never rewrites it; the page re-reads it on focus).

**Tests.** The guess's truth table; cannot test the launchers themselves.

**Visions.** 5 (fewer files) against 2 and 4 (an inferred fact, a second job for the settings file). **Cost.** ≈ 10%
less than A. Rejected.

### Option C — A's start, with an AI switch that reaches open windows at once

**Data.** As A, plus: the shell keeps `Mutex<AiState>` always and gains `turn_ai(on)` (Off → On builds the `Workspace`
and runs the own-pair removal and the sweep under the lock; On → Off stops the agent and keeps or asks about the
checkout); the settings view's toggle calls it in every range window (an event to every process, or each window polling
the file on focus); the page's `RangeStore.ai` becomes a `ShallowRef<RangeStoreAi | null>`, `main.ts` builds the agent
client lazily, every thread view and `aiClose` handle the switch mid-session.

**Files.** A's plus `ai.rs` (state machine), `ui/rangeStore.ts`, `ui/rangeAi*.ts`, `ui/aiClose.ts`, `main.ts`, the thread
views, a focus-time re-read hook in each range window; ≈ 15 more files.

**Risks.** An agent stopped mid-answer, a checkout with changes when the switch goes off in another window (whose close
question?), a sweep racing a command; every AI test doubles for the transition. The fence PM9 and the AI's state owner
(#108: "decided once") reopen.

**Visions.** 1 and 4 lose (a state machine where a constant was), for a gain only for windows already open.
**Cost.** ≈ 2× A's web and shell work. Rejected unless the owner asks for it (§5).

## 3. Recommendation

Option A. It is the only option that keeps rule 4 (an explicit signal: the terminal, `git resolve`, IDE tasks and second
windows can never look like a Dock start), uses one store with one writer, and turns the AI flag, the variable and the
pass-on into one stored switch read once by each window. It costs three sequential slices and no dependency; its one
behaviour change beyond the request — `yamt --mr` outside a GitLab repository now says why in the problem bar — follows
from giving rule 3 one rule.

### 3.1 Decisions (proposed plan §2 #210; the orchestrator records them, DR5)

1. **Start signal.** Linux: the bundle's desktop entry runs `yamt --last-project` (template `src-tauri/yamt.desktop`,
   `bundle.linux.deb.desktopTemplate`; the AppImage reuses it; AppImageLauncher keeps the argument). macOS: `Info.plist`
   `LSEnvironment` sets `YAMT_LAUNCHER=1` (Dock, Finder, Spotlight, `open`); a start with no arguments and the variable
   set is a launcher start. Windows: no launcher rule (nothing comes free); `--last-project` works from a terminal there
   too.
2. **`--last-project`** is a documented flag, alone (with `--help`/`--version` still winning); it is also how a user can
   ask for the same page from a terminal.
3. **`-psn_<…>` arguments are skipped** on every system (Gatekeeper's first open passes one; a terminal never does).
4. **The last project** is `<data_dir>/yamt/last-project`: one absolute repository root and a newline, written at a
   window's start by the merge window (its root), the range window (its root) and the compare window when its page found
   a GitLab project (that repository's root); the compare window without a project writes nothing; a failure is logged
   and never stops the window; a non-UTF-8 root is not remembered; last write wins.
5. **The launcher start** opens the compare window on its merge-request page for the remembered root (what `yamt --mr`
   there opens). Nothing remembered (no file, or a file yamt cannot read — logged), the folder gone, or the folder not in
   a git repository with a GitLab remote: the compare window opens on its files and its problem bar says why.
6. **One rule for "asked for the page at start".** `GitLabProject::None { why: NoProject }`; whenever a window started
   on the page (`--mr`, `--diff=<range> --mr`, a launcher start) has no project, the problem bar says why. A start on the
   files says nothing (as today).
7. **The AI switch** is `ai` in the settings file (`"on"`; absent = off, so older files read as off), set by `set_ai`,
   read by each window once at its start from the same read as its theme; `--ai`, `YAMT_AI`, `MergeRequestState.ai`
   and "Show Diff"'s `--ai` are gone; the leftover sweep runs at the start of a range window while the switch is on.
8. **The switch's place and words.** Settings → "AI agent", Off/On, in the compare and range windows; hint "Takes effect
   in windows opened from now on: range windows answer review comments with the AI, and so do the changes windows the
   merge-request page opens." The command and first message stay in the range window while its AI is on.
9. **Words that named `--ai`**: `AiOff` → "the AI is off; turn it on in Settings, then open the window again.";
   the hidden AI answer → "An AI answer — turn on the AI in Settings to see it".
10. **macOS `PATH`** for a launcher start: `LSEnvironment` also sets `PATH=/opt/homebrew/bin:/usr/local/bin:/usr/bin:
    /bin:/usr/sbin:/sbin` so glab and git from Homebrew are found as from a terminal (open question 3).

Rejected alternatives (for the row): guessing from the environment (option B: `git resolve`, IDE tasks); the last
project in `settings.json` (relocatable, rewritten on every start); a live switch (option C); a `env VAR=1 yamt` Exec line
(AppImageLauncher replaces the first word, `env`); a macOS launcher script as `CFBundleExecutable` (signing, a second
program); a native dialog for rule 3 (no dialog plugin; a new screen).

### 3.2 Proposed risk rows

| id | risk | owner | proving test |
| --- | --- | --- | --- |
| RK81 | a start is misread: a terminal, `git resolve`, an IDE task or a second window with no arguments opens the last project; a Dock/menu start runs the merge start and ends with no window; the desktop entry or the plist loses the signal; `-psn_` refused | `src-tauri/src/args.rs` (`parse`, `StartedBy`), `lib.rs` (`YAMT_LAUNCHER`), `src-tauri/yamt.desktop`, `src-tauri/Info.plist`, `tauri.conf.json` `desktopTemplate` | `no_arguments_merge_unless_launch_services_started_yamt`, `arguments_win_over_the_launcher_variable`, `a_process_serial_number_is_ignored`, `the_desktop_entry_starts_the_last_project`, `the_macos_bundle_marks_a_launch_services_start`, verify step G |
| RK82 | the last project is wrong or unusable: a subfolder or a compare window's folder without a project stored, a torn or relative line read as a folder, a gone or non-GitLab folder opening anything but the window that says why | `yamt-settings` `last_project.rs`; `src-tauri/src/last_project.rs` (`remember`, `launcher_folder`), its three callers | `the_last_root_written_is_the_one_read`, `a_relative_or_empty_line_is_broken`, `a_launcher_start_opens_the_remembered_folder_or_says_why`, `a_compare_window_remembers_only_a_found_project`, `a_range_window_remembers_its_root`, verify steps B–E |
| RK83 | a range window whose page has an agent while its `AiState` is off (or the reverse) — two settings reads at start; the AI reached by a flag, a variable or a pass-on again; an older settings file read as on | `src-tauri/src/window.rs` `open_with_data_folder` (one read), `start_script.rs`; `yamt-settings` `Ai` | `the_start_script_marks_ai_only_for_a_range_window_with_ai_on`, `a_file_without_ai_reads_as_off_and_off_is_not_written`, `the_ai_flag_is_an_unknown_argument`, `show_diff_passes_no_ai_flag`, verify step F |

### 3.3 Shared edits (the docs keeper, once, after the web slice)

`README.md` (+ `.readmer`): usage block (drop `--ai`, add `yamt --last-project`), the AI paragraph (Settings → AI agent;
drop `YAMT_AI`), a paragraph "Start from the Dock or the app menu" (the last project's merge requests; first start says
why; Linux: the `.deb`'s entry or an AppImage integrated by AppImageLauncher). `docs/architecture.md` §3.5 (start
options: `StartedBy`, `LastProject`, the one settings read, `WindowKind::Range { start }`), §3.6 (`ai`, `set_ai`,
`last_project.rs`), §3.9 (`GitLabProject` is the shell's, `none { why }`), §4 and `skill://ipc-contract` (commands:
`set_ai`; `find_gitlab_project`'s `none { why: NoProject }`; drop "`--ai` or `YAMT_AI` only", #144's pass-on).
`skill://project-map` `tree.md` (`crates/settings/src/last_project.rs`, `src-tauri/src/last_project.rs`,
`src-tauri/yamt.desktop`, `src-tauri/Info.plist`, `ui/AiSetting.vue`) and `state.md` (the last project: owner
`yamt-settings` `last_project.rs`, writer `src-tauri` `last_project::remember`; the AI switch: the settings file, each
window's copy decided at its start). `skill://risk-register`: RK81–RK83. `docs/plan.md` §2 #210 with the amendments to
#41, #108, #113, #130, #144, #167 (DR5: the orchestrator). Each slice updates the `AGENTS.md` of the folders it owns.

## 4. Slices

| slice | brief | owner | needs |
| --- | --- | --- | --- |
| 1 | `mr-launch-settings.md` — `Ai`, `set_ai`, the last-project file | rust-impl | — |
| 2 | `mr-launch-shell.md` — the start rule, launcher start, remembering, `GitLabProject` with why, the switch read at start, `--ai` gone, bundle files | rust-impl | 1 landed |
| — | orchestrator: commit `Cargo.lock` if cargo touched it; `just bindings` | orchestrator | 2 landed |
| 3 | `mr-launch-web.md` — `setAi` seam, the switch view, the page's why, words, app-session | web-impl | bindings committed |
| 4 | `mr-launch-verify.md` — gate, WebKit fixture, real app on Linux, bundles | verifier | 3 landed; final pass after the docs keeper |

Strictly sequential: each slice compiles against the previous one's types, so one implementer of this part runs at a
time. The request's other web slices (parts A–C, E; board rows 1–2) run beside slices 1 and 2; slice 3 starts after
they have landed, because it touches `ui/mergeRequests.ts` (the project's start state), `ui/CompareApp.vue` and
`ui/RangeApp.vue`, which part A or E may also edit.

## 5. Open questions (product)

1. With a yamt window already open, a Dock click (macOS) or a click on the pinned entry (Linux) brings that window
   forward instead of opening the last project's merge requests `[INFERENCE: the systems activate a running app]`; and
   when the system does start a second yamt while a compare window is open (an earlier Dock start's included), it opens
   nothing, because only one compare window can be open (#97). Should such a click always show the last project's merge
   requests? (Cost: a "reopen" handler in every window, and a compare window without its tabs or a page in another
   window kind.)
2. On Linux a menu entry exists only with the `.deb` or an AppImage integrated by AppImageLauncher; an AppImage copied
   to `~/.local/bin` (the README's first way) has none, so "add to the app menu" is not possible there. Should yamt offer
   to add its menu entry itself?
3. Started from the Dock, yamt finds programs only in Homebrew's and the system's folders: a glab or AI command installed
   elsewhere (for example `~/.local/bin`) shows "not installed" there while it works from a terminal. Is that acceptable,
   or should a Dock start ask the login shell for its `PATH`?

## 6. To be measured by the verifier (`[INFERENCE]` above)

G1 the deb's and the AppImage's `yamt.desktop` `Exec` lines; G2 the window's `WM_CLASS` against `StartupWMClass=yamt`;
G3 `desktop-file-validate` on the entry if installed. macOS (`LSEnvironment`, Dock activation, `PATH`) is the owner's
check.
