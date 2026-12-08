# Slice mr-review-list-web — review mode sets only the order, its words on the button, Discussions in the title row

Request `docs/slices/request-mr-review-launch.md` parts A, B, E (rules there are the contract's source; read them
first). Amends plan §2 #165 (proposed #209). Base: main `243c897c`.

## Target

**Owned:** `frontend/src/mergeRequests/internal/filters.ts`, `filters.test.ts`, `people.test.ts`, `reviewOrder.ts`,
`reviewOrder.test.ts`, `frontend/src/mergeRequests/index.ts`, `frontend/src/mergeRequests/AGENTS.md`;
`frontend/src/ui/MergeRequestsView.vue`, `MergeRequestReviewMode.vue`, `MergeRequestReviewSort.vue` (delete),
`mergeRequestFilters.ts`, `mergeRequestsShown.ts`, `mergeRequestsText.ts`, `mergeRequestsText.test.ts`,
`mergeRequests.test.ts`, `MergeRequestsPage.test.ts`, `frontend/src/ui/AGENTS.md`.

**Read-only:** everything else, in particular the person view (`mergeRequestPersonView.ts`,
`MergeRequestPersonView.vue`, `MergeRequestPersonPicker.vue`, `mergeRequestPersonView.test.ts`,
`MergeRequestPersonViewPage.test.ts`, `mergeRequests/internal/personDiscussions*.ts`): another slice fixes a defect
there at the same time. Docs outside the two `AGENTS.md` files are the orchestrator's.

## Contract

- **A.** A review pick sets `filters.review` only; every other field of `Filters` (and the search) is unchanged.
  `reviewing(who)` as "replace everything" goes; the one place that writes a pick keeps the spread-and-set rule the
  other edits use. Unchanged: `NO_FILTERS` (Clear filters ends review mode), `isFiltered`, the stored form (#134/#165;
  the `review` key only while on), the gate on `reviewable()` (RK62), `reviewChoices`, `reviewOrdered`.
- **B.** `MergeRequestReviewSort.vue` is deleted, with its place in `MergeRequestsView.vue`. The review-mode button's
  `v-tooltip` and `aria-label` take one text: `REVIEW_MODE` while `reviewSort` is null; `reviewSortedText(viewer,
  loading)` when sorted; `reviewFailedText(viewer, iid, discussionsFailedText(failure, navigator.platform))` when
  failed, and then the button's icon takes `text-problem-error` (the colour the sort icon had). One function or
  computed decides that text (the sort icon's `switch` moves, not copied); the menu's own `aria-label` stays
  `REVIEW_MODE`.
- **E.** The Discussions button (with its tooltip wrapper, `ref`, pressed/disabled rules, `discussionsPressed`,
  `listShownAgain` focus return) moves from the filter row into the `<header>`, directly right of the `<h2>` title,
  before the `ml-auto` group. Nothing else in the header moves.

## Acceptance

- Core tests: a pick with Assignee, Label, Reviewer and Draft set keeps each one and sets the order; a pick with no
  filters sets only the order; Clear filters drops the order. Existing tests asserting the old preset (Reviewer +
  ready) are rewritten to the new rule, not kept.
- Page tests: no sort icon; the button's tooltip/name for off, sorted, sorted with loading rows, and failed (with the
  error colour); the Discussions button inside the header after the title, still opening and leaving the view with
  focus back on it.
- `pnpm -C frontend typecheck`, `lint`, `fmt:check`, `test` clean; `just mutants HEAD` on the changed `.ts` files.
- WebKit fixture (`just app-session start-fixture --name rl --diff --mr list --open-mr --size 1280x800`), dark and
  light: set Draft "drafts" and an Assignee, pick a reviewer in review mode → both filters still set, Reviewer filter
  untouched, rows in review order; hover the button → the order's words; Clear filters → "Review mode" again; the
  Discussions button right of the title; screenshots of the header and the filter row.

## Skills

`skill://vue-conventions`, `skill://ts-conventions`, `skill://verification`.
