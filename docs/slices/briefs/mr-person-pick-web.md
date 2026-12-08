# Slice mr-person-pick-web — "Whose discussions" updates the discussion list

Request `docs/slices/request-mr-review-launch.md` part C (a defect). Base: main `243c897c`.

## Target

**Owned:** `frontend/src/ui/mergeRequestPersonView.ts`, `mergeRequestPersonView.test.ts`,
`MergeRequestPersonView.vue`, `MergeRequestPersonViewPage.test.ts`, `MergeRequestPersonPicker.vue`,
`MergeRequestPersonEntry.vue`, `frontend/src/mergeRequests/internal/personDiscussions.ts`,
`personDiscussions.test.ts`.

**Read-only:** everything else. In particular `MergeRequestsView.vue`, `mergeRequests.ts`, `mergeRequestsShown.ts`,
`mergeRequestsText.ts`, `mergeRequests/index.ts`, both `AGENTS.md` files: another slice edits them at the same time. If
the root cause lies in a read-only file, stop and report it in `deviations_from_brief` with the exact change needed;
do not patch around it in an owned file.

## Contract

- Defect: in the discussion list (`MergeRequestPersonView.vue`, opened by the list's Discussions button), picking a
  person in "Whose discussions" (`MergeRequestPersonPicker.vue` → `pickPerson`) visibly changes nothing. After the
  fix a pick, at once and without a reload, re-sorts `entries` for that person (`personEntries`), updates the header's
  count line (`turnSummaryText(counts, person)`), the picker's chosen name and picture, and each entry's turn words.
- Cause open, no known repro. Reproduce first: in the WebKit fixture (pick a person whose turns differ from Me's, e.g.
  a reviewer of several rows) and in a test at the level where it fails (page test through the real slice if the
  pure function tests pass). The test fails before the fix. Fix the root, not the symptom; plan #163/#185's rules
  (held entries keep their place within one order; a pick sorts afresh) stay.
- Review mode on or off must both work: the view opens for the slice's `viewer` (Me, or review mode's person); a pick
  then overrides it for this view until Back.

## Acceptance

- The failing-first test (name it in the output, with its failure before the fix), then green.
- `pnpm -C frontend typecheck`, `lint`, `fmt:check`, `test` clean; `just mutants HEAD` on the changed `.ts` files.
- WebKit fixture (`just app-session start-fixture --name pp --diff --mr list --open-mr --size 1280x800`), dark and
  light: open Discussions, pick another person → entries re-sorted, count line and picker name changed; pick Me again
  → back; the same with review mode on for a person. Screenshots before and after a pick.

## Skills

`skill://vue-conventions`, `skill://ts-conventions`, `skill://verification`.
