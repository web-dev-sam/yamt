# Slice mr-copy-branch-web — the row's copy button for its source branch name

Feature "copy source branch" build 2 of 2, after `mr-copy-branch-rust` and `just bindings` (`MergeRequestRow` now has
`sourceBranch: string`). Request: `docs/slices/request-mr-copy-branch.md` (read it whole); rules 1–4 and 6 are this
slice's. Wires the window: its commit starts the smoke pass.

Facts (given):

- The row: `frontend/src/ui/MergeRequestRow.vue`; the second line is the `<div class="flex min-w-0 items-center gap-2">`
  holding the `!12 · created …` `<p>` and `MergeRequestLabels`. Row controls carry `data-row-control` and `@click.stop`
  (the description button is the model).
- Copy helper: `frontend/src/ui/copyOrSelect.ts` (`copyOrSelect(text, element)` → `true` on success); the word
  `COPY_FAILED_WORD` in `frontend/src/ui/rangeText.ts:80` ("Copy failed"); success toast time `SUCCESS_SHOWN_MS`
  (2 000 ms) in `frontend/src/ui/mergeRequestToasts.ts`.
- The page's words live in `frontend/src/ui/mergeRequestsText.ts`.
- Rows are built in `frontend/src/ipc/fixtureMergeRequestData.ts` (fixture page, `fromFork` at ~289) and in several
  tests that construct a `MergeRequestRow` (`grep -rln fromFork frontend/src`).

## Target

**Owned:** `frontend/src/ui/MergeRequestRow.vue`, a new `frontend/src/ui/MergeRequestBranchCopy.vue` (if you split
the button out), `frontend/src/ui/mergeRequestsText.ts`, `frontend/src/ui/mergeRequestsText.test.ts`,
`frontend/src/ui/MergeRequestsPage.test.ts`, `frontend/src/ui/mergeRequestRowReplyText.test.ts`,
`frontend/src/ipc/fixtureMergeRequestData.ts`, `frontend/src/ipc/fixtureMergeRequestData.test.ts`,
`frontend/src/ipc/mergeRequestDomain.test.ts`, `frontend/src/ipc/tauriMergeRequests.test.ts`,
`frontend/src/mergeRequests/internal/*.test.ts`, `frontend/src/ui/AGENTS.md` (one sentence on the button).

**Read-only:** everything else, `copyOrSelect.ts`, `rangeText.ts`, `mergeRequestToasts.ts` included (import, do not
move; a needed move goes in `deviations_from_brief`).

## Contract

- Button: lucide `copy` icon, `size-4`, same padding/hover as the description button, `data-row-control`,
  `@click.stop`, placed after the `<p>` and before `MergeRequestLabels`, never shrinking the `<p>` to nothing
  (`shrink-0`).
- Words (in `mergeRequestsText.ts`): `copyBranchTitle(branch)` → `Copy source branch name: <branch>`;
  `copiedBranchTitle(branch)` → `Copied <branch>`; failure uses `COPY_FAILED_WORD`. Tooltip and `aria-label` share them.
- Click: `copyOrSelect(row.sourceBranch, null)`; success → check icon + copied words for `SUCCESS_SHOWN_MS`; failure →
  the copy icon in the error colour (`text-problem-error`) + "Copy failed" for the same time; a second click restarts
  the timer; the timer is cleared on unmount (vueuse first: `useTimeoutFn` or equivalent).
- Fixture rows get distinct `sourceBranch` names; the fork row a bare name.

## Acceptance

- Tests: the words functions; a page test that clicking a row's button writes that row's `sourceBranch` to the
  clipboard and does not emit the page open, success and failure states shown, back to the copy state after 2 s.
- `pnpm -C frontend typecheck`, `lint`, `fmt:check`, `test` clean; `just mutants HEAD` for the changed `.ts`.
- WebKit fixture (`just app-session start-fixture --name cb --diff --mr list --open-mr --size 1280x800`): hover shows
  the words; a click shows the check and does not open the page; dark and light.

## Skills

`skill://vue-conventions`, `skill://ts-conventions`, `skill://verification`.
