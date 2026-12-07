# Slice mr-list-fixes-web — Clear filters empties the search; row messages become bottom-right toasts

Request `docs/slices/request-mr-list-fixes.md` parts A and B (rules, acceptance, non-goals). Proposed plan §2 #207.
Part C is not in this slice. Base: main `93704abf`.

## Target

**Owned:** `frontend/src/ui/MergeRequestsView.vue`, `frontend/src/ui/MergeRequestRow.vue`,
`frontend/src/ui/mergeRequests.ts`, `frontend/src/ui/mergeRequests.test.ts`, `frontend/src/ui/mergeRequestActions.ts`,
`frontend/src/ui/mergeRequestActions.test.ts`, `frontend/src/ui/mergeRequestsPages.ts`,
`frontend/src/ui/mergeRequestsText.ts`, `frontend/src/ui/mergeRequestsText.test.ts`,
`frontend/src/ui/mergeRequestRowReplyText.ts`, `frontend/src/ui/mergeRequestRowReplyText.test.ts`,
`frontend/src/ui/MergeRequestsPage.test.ts`, new `frontend/src/ui/mergeRequestToasts.ts` (+ `.test.ts`), new
`frontend/src/ui/MergeRequestToasts.vue`, `frontend/src/ui/AGENTS.md`.

**Read-only:** everything else (`mergeRequests/` core, `searchText.ts` `DISMISS_LABEL`, `tooltip.ts`, the fixture
source). A needed edit elsewhere goes in `deviations_from_brief`.

**Non-goals:** request "Non-goals"; part C (the conflict icon's hover).

## Contract

- **A, one rule.** `clearAll` as the View calls it (`requests.clearAll`, today the remembered filters' `clearAll`)
  also empties the slice's `search` (the same write as `setSearch("")`). The "Clear filters" button's `v-if` reads one
  computed: filters set (`isFiltered`) or search text non-empty. The search stays never stored, kept through Refresh.
  Flip the existing test "Clear filters keeps the search" in `mergeRequests.test.ts` to the new rule (it is a
  contract test; do not keep the old one).
- **B, one owner of toasts (vision 2).** `mergeRequestToasts.ts` holds the window's toast list and is its only writer:
  a `Toast` is `{ id, iid, title, text, refused }` (names may differ; `id` unique per toast); `show(...)` replaces the
  toast of the same `iid` (rule 4) else appends, dropping the oldest beyond four (rule 2); `dismiss(id)`; a success
  (`refused: false`) schedules its own `dismiss` after 8 000 ms (one named constant), a replaced or dismissed toast's
  timer is cleared. Timers through injected deps or fake timers in tests, no real waits.
- **Writers call `show`, rows stop drawing lines.** `createRowActions` (`mergeRequestActions.ts`) on a reply, and
  `mergeRequestsPages.ts` on an open refusal, call `show` with the existing words (`rowReplyText`,
  `openReplyText`; words unchanged, rule 5). The `RowActing` `replied` state and the `Opening` `refused` state are
  dropped if nothing else reads them after this (clean cutover: no dead state, no dead branch in
  `MergeRequestRow.vue`); keep `running`/`fetching` (spinner, disabled state). The row's title for the toast comes
  from the row the writer already has, or from the shown rows by iid (choose the one with no second source).
- **`MergeRequestToasts.vue`** (presentational, VU15): fixed/absolute bottom-right of the page (`MergeRequestsView.vue`
  renders it once; it overlays, never shifts layout), `ol`/`ul` newest last, each toast a bordered panel (the window's
  panel and border tokens; error colour tokens as `text-problem-error` for refusals), `!<iid>` + truncated title on
  the first line (`mergeRequestReference`), the message below (wraps), a × button with `DISMISS_LABEL` and Lucide `x`
  as the page problem bar. `role="alert"` for refused, `role="status"` otherwise. No separator characters (VU18).
- Logging: a toast shown logs nothing new (the replies are already logged where they are today).

## Change

1. Part A in `mergeRequests.ts` (+ test flip, + a test: only search text set → button condition true, Clear empties it).
2. `mergeRequestToasts.ts` + tests: replace by iid, cap four dropping oldest, success auto-dismiss at 8 s (fake timers),
   refusal never auto-dismissed, dismiss clears the timer.
3. Writers switched; `MergeRequestRow.vue` loses both `<p role="status">` lines; obsolete state and text paths removed.
4. `MergeRequestToasts.vue` in `MergeRequestsView.vue`; page test (`MergeRequestsPage.test.ts`) asserting a refused
   Resolve renders a toast with the text and no line under the row.
5. `ui/AGENTS.md`: the search paragraph (request #2150 text "not cleared by Clear filters" → cleared by it) and the
   row-reply paragraph (toasts, `mergeRequestToasts.ts` the one writer).

## Acceptance

- `pnpm -C frontend typecheck`, `lint`, `fmt:check`, `test` clean; `just web-unused` clean.
- WebKit fixture (the merge-request list fixture; `just app-session start-fixture` with its merge-request case), 1280×800,
  dark and light: a filter + search set → Clear filters empties both; search only → button visible, empties it.
  A Resolve whose fixture reply is a refusal → toast bottom right naming `!<iid>`, error colour, nothing under the
  row; × closes it; repeat twice on the same row → one toast. A success reply (if the fixture has one) closes after
  8 s. Shots of the toast stack.
- `just mutants HEAD` (report killed/survived for `mergeRequestToasts.ts`, `mergeRequests.ts`).

## Skills

`skill://vue-conventions`, `skill://ts-conventions`, `skill://verification`.
