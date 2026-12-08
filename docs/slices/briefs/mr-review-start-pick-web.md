# Slice mr-review-start-pick-web — a review-mode pick right after a Dock start re-sorts the list

Owner report (session 65, macOS, 0.7.8): "when I open via dock and immediately select a review mode person, the list
doesn't change; when I press Clear filters and re-press the review mode person the list changes correctly". A defect,
cause open. Base: main `83400b17`.

## Target

**Owned:** `frontend/src/ui/mergeRequest*.ts` and their tests, `frontend/src/ui/mergeRequests*.ts` and their tests,
`frontend/src/ui/startScreen.ts` and its test, `frontend/src/ui/MergeRequestsView.vue`,
`frontend/src/ui/MergeRequestReviewMode.vue`, `frontend/src/ui/MergeRequest*Page.test.ts`,
`frontend/src/mergeRequests/internal/**`, `frontend/src/mergeRequests/index.ts`.

**Read-only:** everything else (`src-tauri/`, `crates/`, `frontend/src/ipc/`, `settings.ts`, the window stores, both
`AGENTS.md` files). If the root cause lies in a read-only file, stop and report it in `deviations_from_brief` with the
exact change needed; do not patch around it in an owned file.

## Contract

- Expected: after the window opens on the merge-request page (the Dock start: `yamt --last-project` with
  `YAMT_LAUNCHER` set, `openAtStart` → `findProject` → `show`), the first pick in review mode's picker sorts the list for
  that person as a pick made later does (plan §2 #165, #209: a pick sets only `filters.review`, every filter and the
  search stay). Rows whose discussions are still loading move when they arrive (`reviewSortedText`'s promise).
- Cause open. Reproduce first, at start-up timing: the page opened straight from start (fixture `--mr list`, and the real
  app started as the launcher starts it), pick a person while the list and its discussions are still loading, then
  compare with Clear filters + the same pick. Leads to rule in or out, each with evidence:
  1. Start-up race: `windowStartSteps` runs `loadSettings` beside `openAtStart`; `discussionDetails` starts as
     `startSettings`' value; `createRememberedFilters`' `watch(reviewable)` and the queue's `watch(mode)` react to it.
  2. Discussions still loading: the review order ranks a row without details as no turns, so the first order can equal
     the normal one; check that rows really move as each answer lands (`shown`'s `previous`/`keptInPlace`, a held row,
     a first load's swap or `rowsReplaced` dropping the entries, a queue that stops).
  3. The remembered filters of the last session (Reviewer, Draft, labels) stay through a pick by design (#209) and
     Clear filters removes them: if that alone explains the report, change nothing and say so with the fixture's
     evidence (rows before/after each step).
  4. Anything that writes `filters`/storage or swaps the rows on the window's first focus/activation.
- The test fails before the fix, at the level where it fails (a page test through the real slice and start steps if
  the pure functions pass). Fix the root, not the symptom. Review mode's rules stay: Clear filters is the only way out;
  `review` reads null while details are not "full".

## Acceptance

- The failing-first test named in the output with its failure before the fix, then green.
- `pnpm -C frontend typecheck`, `lint`, `fmt:check`, `test` clean; `just mutants HEAD` on the changed `.ts` files.
- WebKit fixture opened on the page with slow discussion answers: pick a person at once → the list re-sorts as the
  answers land; the same pick after Clear filters gives the same order. Screenshots before and after.
- Real app started the launcher's way (`YAMT_LAUNCHER=1 … --last-project`, fake glab) on Linux: the same check. macOS
  itself is the owner's check; say what was not run.

## Skills

`skill://vue-conventions`, `skill://ts-conventions`, `skill://verification`, `skill://risk-register`.
