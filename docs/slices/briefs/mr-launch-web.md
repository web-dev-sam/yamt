# Slice MrLaunchWeb — the AI switch in Settings, the page's "why" at start, the words that named `--ai`, app-session

Feature: Dock / app-menu start and the AI switch (request `docs/slices/request-mr-review-launch.md` part D rules 3, 5,
6; design `docs/slices/briefs/mr-launch-design.md` option A, decisions 5, 6, 8, 9; proposed plan §2 #210). Starts once
`MrLaunchShell` has landed and the orchestrator has committed `just bindings`, and after board rows 1–2 (parts A–C,
E) have landed (shared files `ui/mergeRequests.ts`, `ui/CompareApp.vue`, `ui/RangeApp.vue`).

## Target

Owned: `frontend/src/ipc/ChunkSource.ts`, `frontend/src/ipc/tauri.ts`, `frontend/src/ipc/tauri.test.ts`,
`frontend/src/ipc/fixtureSettings.ts`, `frontend/src/ipc/fixtureSettings.test.ts`, `frontend/src/ipc/domain.ts`,
`frontend/src/ipc/index.ts`, `frontend/src/ipc/mergeRequestDomain.ts`, `frontend/src/ipc/fixtureMergeRequests.ts`,
`frontend/src/ipc/fixtureMergeRequests.test.ts`, `frontend/src/ipc/AGENTS.md`; `frontend/src/ui/settings.ts`,
`frontend/src/ui/settings.test.ts`, `frontend/src/ui/settingsStore.ts`, `frontend/src/ui/settingsStore.test.ts`,
`frontend/src/ui/store.ts`, `frontend/src/ui/compareStore.ts`, `frontend/src/ui/compareStore.test.ts`,
`frontend/src/ui/rangeStore.ts`, `frontend/src/ui/rangeStore.test.ts`, `frontend/src/ui/startScreen.ts`,
`frontend/src/ui/startScreen.test.ts`, `frontend/src/ui/mergeRequests.ts`, `frontend/src/ui/mergeRequests.test.ts`,
`frontend/src/ui/problem.ts`, `frontend/src/ui/problem.test.ts`, `frontend/src/ui/problemText.ts`,
`frontend/src/ui/problemText.test.ts`, `frontend/src/ui/aiText.ts`, `frontend/src/ui/aiText.test.ts`,
`frontend/src/ui/rangeThreadText.ts`, `frontend/src/ui/rangeAiView.test.ts`, `frontend/src/ui/AiSetting.vue` (new),
`frontend/src/ui/CompareApp.vue`, `frontend/src/ui/RangeApp.vue`, `frontend/src/ui/AGENTS.md`;
`frontend/scripts/app-session/args.ts`, `args.test.ts`, `startArgs.ts`, `startArgs.test.ts`, `start.ts`.

Read-only: everything else — `frontend/src/ipc/bindings.ts` (generated), `frontend/src/main.ts` (it keeps reading
`data-ai` as today), `frontend/src/agent/**`, the AI views (`AgentSettings.vue`, `AiTurn`, `AiStep`, `EditDiff`,
`aiClose`), `frontend/src/mergeRequests/**`, the page views (`ui/MergeRequest*.vue`), `src-tauri/**`, `crates/**`,
`README.md`, `docs/**`, `.omp/skills/**` (design §3.3). A test file outside `Owned` that only needs a fixture literal
updated for the new `GitLabProject` or `StoredSettings` shape: change it and list it in `deviations_from_brief`.

Non-goals: switching the AI in an open window (design §1.5); the switch in the merge window (no merge-request page and
no range there, as "Discussion details", #163); showing the agent's command fields outside the range window (#113 kept:
`AgentSettings` while that window's AI is on); a project picker; anything the page does once it found a project.

## Contract

Generated (after `just bindings`, from the shell slice's contract):

```ts
export type Ai = "off" | "on";
export type StoredSettings = { /* the six fields */ ai: Ai };
export type NoProject =
  | { kind: "notRemembered" }
  | { kind: "folderGone"; folder: string }
  | { kind: "notOnGitLab"; folder: string };
export type GitLabProject = { kind: "none"; why: NoProject } | { kind: "found"; repository: string };
commands.setAi(current: StoredSettings, ai: Ai): Promise<Result<SettingsRead, IpcError>>;
```

Fixed (add-only):

```ts
// ipc/ChunkSource.ts (SettingsSource), tauri.ts, fixtureSettings.ts — as setDiscussionDetails
setAi(current: StoredSettings, ai: Ai): Promise<SourceResult<SettingsRead>>;
// ipc/domain.ts: `export type Ai = Generated.Ai` (as DiscussionDetails); mergeRequestDomain.ts:
export type NoProject = Readonly<Generated.NoProject>;  // GitLabProject's alias unchanged

// ui/settings.ts
SettingsInUse.ai: Ai;            // startSettings: "off"
SettingsActions.setAi(ai: Ai): Promise<void>;   // and "setAi" in settingsStore.ts's SettingsStore Pick

// ui/mergeRequests.ts — the project before its first answer is not "none"
export type ProjectState = { readonly kind: "looking" } | GitLabProject;   // initial { kind: "looking" }

// ui/problem.ts
| { readonly action: "openMergeRequests"; readonly why: NoProject }

// ui/startScreen.ts
export async function openAtStart(
  mergeRequests: MergeRequests,
  screen: StartScreen,
  report: (problem: Problem) => void,
): Promise<void>;
// after findProject, only for screen "mergeRequests": found → show(); none → report({ action:
// "openMergeRequests", why }); looking (the find failed and reported itself) → nothing. A "files" start reports nothing.
```

Words (exact):

- Settings section `ui/AiSetting.vue` (in `aiText.ts`, `AI_SWITCH_TEXT`): heading "AI agent"; `ChoiceButtons` "Off" /
  "On" (pressed = `settings.ai`, pick → `setAi`); hint "Takes effect in windows opened from now on: range windows answer
  review comments with the AI, and so do the changes windows the merge-request page opens." Built as
  `MergeRequestDiscussionSetting.vue` (section `aria-labelledby`, `h3`, hint `p.mt-1.text-fg-muted`). Placed in
  `CompareApp.vue`'s and `RangeApp.vue`'s `SettingsView` slot after `MergeRequestDiscussionSetting` (range: before
  `AgentSettings`). Not added to `windowFence.ts` `AI_FILES` (the compare window shows it).
- `problemText.ts`: "Could not open the merge requests: " followed by — `notRemembered`: "yamt has not opened a project
  yet. Start yamt once in a repository (yamt --mr there opens its merge requests); later starts from the Dock or the app
  menu open that project's merge requests." — `folderGone`: "`<folder>`, the project yamt opened last, is gone." —
  `notOnGitLab`: "`<folder>` is not in a git repository with a remote on a GitLab server." (no backticks in the text;
  the folder as sent). `AiOff`: "the AI is off; turn it on in Settings, then open the window again."
- `rangeThreadText.ts` `AI_ANSWER_TEXT`: "An AI answer — turn on the AI in Settings to see it".

Fixture: `fixtureMergeRequests.ts` answers no script with `{ kind: "none", why: { kind: "notOnGitLab", folder:
"/home/sam/notes" } }` (a named constant).

app-session: `start-app --ai` is refused: "start-app --ai is gone: the AI is a setting now; pass --settings
'{"ai":"on"}'" (`start-fixture --ai` unchanged: the fixture's `?ai`). `start-app --last-project` is an opening of its
own (`Opening` gains `{ kind: "lastProject" }`): the app gets exactly `["--last-project"]`, no repository is made, the
driver starts in the session folder (not a repository), `--glab <scenario>` is accepted with it, `--repo`, `--fresh-repo`,
`--diff`, `--range` and `--mr` are refused with it. `start-fixture --open-mr` is accepted without `--mr` (the page asked
for with no project: `?diff&open=mergeRequests`). USAGE in `args.ts` says all three.

## Change

1. The settings seam: `setAi` through `ChunkSource.ts`, `tauri.ts`, `fixtureSettings.ts` (+ the `ai` field wherever
   `StoredSettings` is built), `settings.ts` (`SettingsInUse`, `startSettings`, `storedSettings`, `sameStored`, `adopt`,
   `settingsActions`), `settingsStore.ts`'s Pick, each root store's registered store (`store.ts`, `compareStore.ts`,
   `rangeStore.ts`).
2. `AiSetting.vue` + `aiText.ts`; the two roots' slots.
3. The page's why: `ProjectState` in `mergeRequests.ts`; `Problem` + `problemText.ts` (+ `problem.ts`'s log fields for
   the new action); `openAtStart` with `report`; `compareStore.ts` and `rangeStore.ts` pass `(problem) => report(state,
   problem)`; the fixture's none.
4. The two `--ai` words.
5. app-session: `args.ts`, `startArgs.ts`, `start.ts`.
6. `AGENTS.md` of `ui/` and `ipc/` (the switch, the why, the words' homes).

## Acceptance

Tests (vitest, names as written; new behaviour fails before the change):

- `settings.test.ts`: `the_settings_in_use_start_with_the_ai_off`, `setAi_sends_the_settings_in_use_and_adopts_the_answer`
  (the `current` sent holds every field, `ai` included); `tauri.test.ts`: `setAi sends the settings in use and the
  switch, and returns the read or the error`; `fixtureSettings.test.ts`:
  `setAi_replaces_the_value_keeps_the_rest_and_the_next_load_reads_it`.
- `startScreen.test.ts`: `asked_for_the_page_without_a_project_the_window_says_why` (each of the three whys reported
  once, the page not shown), `a_files_start_without_a_project_reports_nothing`, `a_found_project_opens_the_page_and_reports_nothing`,
  `a_failed_find_reports_only_its_own_problem`.
- `mergeRequests.test.ts`: `the_project_is_looking_until_the_first_answer`.
- `problemText.test.ts`: the three whys' texts, `AiOff`'s new text; `rangeAiView.test.ts`: the hidden answer's text.
- `compareStore.test.ts` / `rangeStore.test.ts`: start-up with `?open` asked and no project puts the
  `openMergeRequests` problem in the window's bar.
- app-session `args.test.ts` / `startArgs.test.ts`: `--ai` refused with its words; `--last-project` → `["--last-project"]`,
  no repo, the session folder as the driver's folder; its refusals; `--open-mr` alone.

Commands: `pnpm -C frontend test`, `pnpm -C frontend typecheck`, `pnpm -C frontend lint` (fences incl. PM7, PM9,
PM10), `just mutants HEAD` (survivors on changed lines killed or kept with their reason).

WebKit fixture (private display, `skill://verification`): `just app-session start-fixture --name s --diff`, open
Settings: "AI agent" with Off pressed and the hint; press On → On pressed; shots dark and light. `--range-case review`:
the same section above "AI" (`?ai`) or alone (no `?ai`). `start-fixture --name w --diff --open-mr`: the problem bar
reads "Could not open the merge requests: /home/sam/notes is not in a git repository with a remote on a GitLab
server."; shots dark and light. Paste the read texts.

## Skills

`skill://ts-conventions`, `skill://vue-conventions`, `skill://ipc-contract` (IPC2, IPC7: the seam's three
implementations), `skill://risk-register` (RK82, RK83 as proposed in the design §3.2), `skill://verification`.
