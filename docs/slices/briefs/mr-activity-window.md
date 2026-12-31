# Slice mr-activity-window — the activity button, the yellow dot and its timeline box

Feature "merge-request activity", build 3 of 3, after `mr-activity-state`. `useMergeRequests()` then carries
`activity`, `activityPeople`, `activityEntries`, `pickActivityPerson`, `pickActivityRange` and `turnActivityOff`
(Contract of `docs/slices/briefs/mr-activity-state.md`). Request: `docs/slices/request-mr-activity.md` (read it
whole); rules 1–4 and 6's looks are this slice's. Design: `docs/slices/briefs/mr-activity-design.md` §5, §7 (read
those). This slice wires the window: its commit starts the smoke pass.

Facts (given):

- **The filter row.** `ui/MergeRequestsView.vue` ~205-250. `MergeRequestReviewMode` (shown only with
  `discussionDetails === 'full'`) is followed by the Clear filters button. The bar's one hover menu is `useHoverMenu<MenuFor>`
  (~81-86) with `MenuFor = ListFilter | "review"`; `partOf(which)` (~124) finds each opener; `menu:` finds the open
  menu. `MergeRequestReviewMode.vue` is the model for a menu button that takes the bar's `open`/`above` and emits
  `openerClick`, `pointerEnter`, `pointerLeave` and `menuKey`. It shows `border-primary` while on, and
  `LoaderCircle animate-spin` with `aria-busy` while waiting (plan #209).
- **The menu box.** `ui/MergeRequestMenu.vue` (`choices`, `name`, `open`, `above`; the slot gets the narrowed
  `shown`; it narrows above `NARROW_FROM`). `ui/MergeRequestPersonPicker.vue` is the model for the person lines
  (`menuitemradio`, `Check`, `MergeRequestPicture size="box"`, `viewerKey(line.value)`). `ui/menuKeys.ts`: Arrow
  Up/Down step through `[role=menuitem…]`, and Escape or Tab close.
- **The row.** `ui/MergeRequestRow.vue`: the row is `<li><div class="flex items-center gap-3">`, and its first child
  is the author's `MergeRequestPicture`. Row controls carry `data-row-control` and `@click.stop`. The row gets `now`
  (ms, the page's minute clock) as a prop.
- **A hover box per row.** `ui/MergeRequestLinks.vue` with `ui/useHoverBox.ts` (`area`, `opener`, `box`; `open`,
  `placement`, `on`, `keepFocus`). Pages open through `useMergeRequests().openPage(kind, page)`; the kind for a
  note's page is `"discussion"` (`mergeRequestsText.ts:17` `PageKind`).
- **Shared helpers** (from `../mergeRequests`): `agoText(time, now)` (`relativeTime.ts:17`), `dateTimeText(at)` →
  `DD.MM.YYYY, HH:MM` (`dueDate.ts:74`), `noteExcerpt(text)` (`discussions.ts:238`: 3 lines, 280 characters),
  `viewerKey`, `timeline`, `ACTIVITY_RANGES`, `daysRange`, `MAX_DAYS`, `sameRange`.
- **Failure words.** `ui/mergeRequestsText.ts` `glabRefusalText(answer)` and `problemText({ action: "mergeRequests",
  step: "activity", cause }, platform)`. `discussionsFailedText` (`:105`) shows how the two combine.
- **The palette.** Every `--color-*` token lives in `src/style.css` `@theme` (yamt Dark) and in each of the nine
  `src/themes/*.css` blocks (`frontend/scripts/themes.ts` `missing-token`, `no-source`). Each theme value carries
  its source comment, as the ANSI lines do. `frontend/scripts/contrast.ts` holds the ANSI 4.5:1 rule
  (`ansiContrastFindings`), and `themes.test.ts` tests it. The theme yellows (ANSI source values):
  - yamt Dark and WebStorm Dark `#e5bf00`
  - VS Code Dark `#f5f543`
  - Zed Dark `#ffd885`
  - Atom Dark `#e5c07b`
  - yamt Light and WebStorm Light `#ecc32c` (bright) / `#b28c00`
  - VS Code Light `#b5ba00` / `#949800`
  - Zed Light `#d2b67c`
  - Atom Light `#cb7701`
  - Panels are in each file's `--color-panel`.
- **Words** live in `ui/*Text.ts` files. Separators such as `·`, `|`, `•` and `-` are never used between parts
  (VU18).

## Target

**Owned:**

- Components: `frontend/src/ui/MergeRequestActivityMenu.vue` (new), `frontend/src/ui/MergeRequestActivityDot.vue`
  (new), `frontend/src/ui/MergeRequestActivityEntry.vue` (new).
- Words: `frontend/src/ui/mergeRequestActivityText.ts` (new), `frontend/src/ui/mergeRequestActivityText.test.ts`
  (new).
- Page tests: `frontend/src/ui/MergeRequestActivity.test.ts` (new), `frontend/src/ui/MergeRequestsPage.test.ts`.
- Wiring: `frontend/src/ui/MergeRequestRow.vue`, `frontend/src/ui/MergeRequestsView.vue`.
- Colour: `frontend/src/style.css`, `frontend/src/themes/*.css`, `frontend/scripts/contrast.ts`,
  `frontend/scripts/themes.ts`, `frontend/scripts/themes.test.ts`.
- Docs and evidence: `frontend/src/ui/AGENTS.md` (one paragraph), `.omp/run/shots/mr-activity/**`.

**Read-only:** everything else: the state slice's files, `MergeRequestMenu.vue`, `useHoverBox.ts`,
`MergeRequestPicture.vue`, `mergeRequestsText.ts` (import; a needed change goes in `deviations_from_brief`).

**Non-goals:** a label or count on the dot, an animation, hiding rows, several people, a retry button (request
non-goals; Refresh retries).

## Contract (fixed; you may add, never change)

- **`MergeRequestActivityMenu.vue`.**
  - Props `{ lines: readonly PersonLine<Person>[]; shown: ActivityShown | null; open: boolean; above: boolean }`;
    emits `{ pickPerson: [person: Viewer]; pickRange: [range: ActivityRange]; off: []; openerClick: [];
    pointerEnter: []; pointerLeave: []; menuKey: [event: KeyboardEvent] }`; exposes `{ opener, menu, narrowBox }`.
  - The opener is an icon-only button with Lucide `activity`, `aria-haspopup="menu"`, `aria-expanded`, and
    `aria-label` equal to its tooltip:
    - off: `ACTIVITY_OFF`;
    - on: `activityTitle(person, range)` with `border-primary`;
    - loading: `activityLoadingText(…)` with `LoaderCircle animate-spin` and `aria-busy`;
    - failed: `activityFailedText(…)` with the icon `text-problem-error`.
  - The menu, in order:
    - "Person" (the narrowed `lines` as `menuitemradio`);
    - "Range" (`ACTIVITY_RANGES` as `menuitemradio`, `aria-disabled` while off);
    - a `menuitemradio` "Last [N] days" holding `<input type="number" min="1" max="365">`. `daysRange(value)` null
      → `aria-invalid` and nothing emitted. Enter in the field or a click on the item emits `pickRange`. Arrow
      Up/Down and Home/End in the field stop propagation, so they stay in the field. Disabled while off.
    - "Off" (`menuitem`), only while on.
  - A pick does not close the menu.
- **`MergeRequestsView.vue`.**
  - `MenuFor = ListFilter | "review" | "activity"`; the activity menu is a third kind of opener of the same
    `useHoverMenu`.
  - `<MergeRequestActivityMenu>` sits right after `MergeRequestReviewMode` and before Clear filters, shown whenever
    the page has a GitLab project.
  - Its emits go to `pickActivityPerson`, `pickActivityRange` and `turnActivityOff`.
- **`MergeRequestRow.vue`.**
  - While `activity !== null`, the first child of the row's flex is `<span class="flex w-4 shrink-0
    justify-center">`, holding `<MergeRequestActivityDot>` only when `timeline(entries, now, range)` is non-empty.
  - The slot is absent while off.
- **`MergeRequestActivityDot.vue`.**
  - Props `{ entries: readonly TimelineEntry[]; shown: ActivityShown; now: number }` (entries already in range,
    newest first).
  - A `button` with `data-row-control`, `@click.stop`, `aria-haspopup="dialog"`, `aria-expanded`, and `aria-label`
    `activityDotLabel(person)`. It holds `<span class="relative flex size-4 items-center justify-center"><span
    class="absolute inset-0 rounded-full bg-activity/30"/><span class="size-2 rounded-full bg-activity"/></span>`.
    It is static.
  - The box (`useHoverBox`): a header with `MergeRequestPicture :person="shown.line?.person ?? null"`, the name and
    `rangeText(range)`; then a list of `MergeRequestActivityEntry`, newest on top, scrolling past `max-h-[60vh]`.
- **`MergeRequestActivityEntry.vue`.**
  - One `li`: the kind's icon (design §5 table), `activityWords(what)`, and the age `agoText(at, now)` with the
    tooltip `dateTimeText(at)`.
  - A comment adds `noteExcerpt(text)` as text (never markup). Commits add their titles, then `moreCommitsText(n)`
    when `count > titles.length`.
  - A comment or resolve whose `page` is not null is a button opening it (`openPage("discussion", page)`).
- **Token.** `--color-activity` in `@theme` and in all nine theme blocks. Dark themes take the yellow above as is.
  Light themes take their yellow lowered in lightness until it is at least 3:1 over the block's `--color-panel`,
  with the comment saying so (as the ANSI lines say "lowered to 4.5:1"). `contrast.ts` gains rule `activity-contrast`
  (`--color-activity` under 3:1 over the same block's panel is reported), called where `ansiContrastFindings` is.
- **Words** (`mergeRequestActivityText.ts`; exact strings in design §5):
  - `ACTIVITY_OFF`, `activityTitle(person: Viewer, range)`, `activityLoadingText(person, range, answered, asked)`,
    `activityFailedText(person, range, row, why)`;
  - `rangeText(range)`, `rangeLabel(range)` (menu), `ACTIVITY_PERSON`, `ACTIVITY_RANGE`, `LAST_WORD`, `DAYS_WORD`,
    `OFF_WORD`;
  - `activityDotLabel(person)`, `activityWords(what: TimelineEntry["what"])` (an exhaustive `switch`),
    `moreCommitsText(n)`;
  - `activityFailureText(failure: ActivityFailure, platform)`: refused → `glabRefusalText`, failed → `problemText`
    step `"activity"`.

## Change

1. **Words and their tests.** Every kind, both person forms, every range form; `rangeText` for days 1 ("last 24
   hours") and n.
2. **The colour.** The token in ten blocks with sources and the 3:1 lowering for light themes; the `activity-contrast`
   rule and a failing-path test in `themes.test.ts` (`activity_below_three_to_one_over_the_panel_is_reported`,
   RK86).
3. **The components.** Per the Contract; `MergeRequestActivityEntry` takes one entry and `now`.
4. **The wiring.** In `MergeRequestsView.vue` and `MergeRequestRow.vue`. The row reads `activity` and
   `activityEntries` through `useMergeRequests()`, as it reads `description` today.
5. **The page test** (`MergeRequestActivity.test.ts`, fixture source `?mr=list` with fake timers at
   2026-12-31T12:00:00Z, so the rows' own "opened" times, 2026-10-30 and older, fall outside 1–4 weeks):
   - **Menu:** picking anna (first pick: 1 week) shows dots on 640 and 636 only.
   - **Box:** hovering 640's dot shows the header and entries newest first with their words and ages; a comment's
     click opens its page.
   - **Range:** switching to 2 weeks adds 633.
   - **Persons:** sam's 639 is in 1 week and 638 is not; "Last 3 days" shows 637 and not 635; with 3 months 630 is
     in and 629 is not; chiara (1 week) shows no dot.
   - **Failure:** dmitri turns the button to the error colour with words naming !640.
   - **Off:** removes the slot.
   - **Storage:** Clear filters keeps the dots; a new store over the same storage (reload) restores the choice.
6. **Screenshots.** WebKit fixture, dark and light, into `.omp/run/shots/mr-activity/`: `menu-dark.png`,
   `menu-light.png` (the menu open with a person chosen), `list-dark.png`, `list-light.png` (dots on some rows,
   others aligned without), `box-dark.png`, `box-light.png` (sam on 640, 1 week, a timeline of several kinds).

## Acceptance

- `mergeRequestActivityText.test.ts` (every kind's words, range words, both person forms, failure words),
  `MergeRequestActivity.test.ts` (step 5's cases), the RK86 detector test.
- `pnpm -C frontend typecheck`, `lint`, `fmt:check`, `test`, the palette and themes tests clean; `just mutants HEAD`
  for the changed `.ts`.
- WebKit fixture: `just app-session start-fixture --name act --diff --mr list --open-mr --size 1280x800`.
  - Open the activity menu (click), pick Anna Berg, then sam ("Me"), then the ranges. Hover 640's dot. Switch to
    yamt Light through the window's Settings and repeat the shots.
  - observed: the button's tooltip words; dots on the expected rows; the box's newest-first timeline with icons,
    ages and the exact time on hover; the six screenshot paths in `smoke_evidence`; the console has no errors.
  - `just app-session stop --name act`.

## Skills

`skill://vue-conventions`, `skill://ts-conventions`, `skill://verification`, `skill://risk-register` (RK58's
pattern, the proposed RK86).
