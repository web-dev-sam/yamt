# Slice copy-unreviewed — ⋮ menu in the range Files header copying the unreviewed paths

Request `docs/slices/request-copy-unreviewed.md` (rules 1–5, acceptance, non-goals). Plan §2 #204 (extends #196, #201).
Base: main `3b048f90`.

## Target

**Owned:** `frontend/src/ui/FileList.vue`, `frontend/src/ui/RangeApp.vue`, `frontend/src/ui/RangeFilesMenu.vue` (new)
and `frontend/src/ui/RangeFilesMenu.test.ts` (new), `frontend/src/ui/rangeFolderSums.ts` and
`frontend/src/ui/rangeFolderSums.test.ts`, `frontend/src/ui/rangeText.ts` and `frontend/src/ui/rangeText.test.ts`,
`frontend/src/ui/AGENTS.md`.

**Read-only:** everything else. `useDropdownMenu.ts`, `menuKeys.ts`, `copyOrSelect.ts`, `fileTree.ts` (`sidebarOrder`),
`rangeReviewed.ts`, `rangeStore.ts` used as they are. Doc lines beyond `ui/AGENTS.md` go in `deviations_from_brief`.

**Non-goals:** request "Non-goals".

## Contract

- **One "not reviewed" rule (vision 2).** `rangeFolderSums.ts` already says a file is left when
  `marks.get(id) !== "reviewed"` (`leftToReview`). Add `unreviewedPaths(files, marks, mode): readonly string[]` beside
  it: `sidebarOrder(files, mode)` filtered by that same rule, mapped to `path`. Both functions read one named predicate
  (e.g. `isLeftToReview(marks, id)`), so the rule lives once. Joining with `\n` happens at the call site or in the
  menu, not in a second helper.
- **`FileList.vue`** gets one optional slot `menu` rendered right of the list/tree toggle button (declared in
  `defineSlots` as `menu?(): unknown`). No new props; the merge window passes nothing and renders as today.
- **`RangeFilesMenu.vue`** (new, presentational, VU15 reason: a menu with its own open state does not belong in the
  composition root): props `paths: readonly string[]`; the opener is a `<button>` with Lucide `ellipsis-vertical`,
  `aria-haspopup="menu"`, `aria-expanded`, title/aria-label from `rangeText.ts`, classes as FileList's toggle button
  (`rounded p-1.5 hover:bg-hover`, `size-4` icon, `@mousedown.prevent`). The menu follows `CompareLanguagePicker.vue`
  (`useDropdownMenu`, `role="menu"`, `menuKey`, one `role="menuitem"` button). If the sidebar's box clips an
  absolute menu, teleport it as `ServerGroup.vue` does. Disabled when `paths.length === 0` (`aria-disabled` or
  `disabled`, title = the "every file reviewed" sentence). Click → `navigator.clipboard.writeText(paths.join("\n"))`
  through the existing `copyOrSelect(text, null)`; `true` → `close()`; `false` → label = failure word, menu stays,
  `log.warn("range.copy_unreviewed_failed", …)`; the failure label resets when the menu closes.
- **Words** in `rangeText.ts`: the opener's label (e.g. "More actions"), the item "Copy unreviewed paths", the failure
  word "Copy failed", the disabled title "Every file is reviewed". No separator characters (VU18).
- **`RangeApp.vue`** stays a composition surface (VU16): one computed `unreviewedPaths(files, marks, listMode.mode)`
  and `<template #menu><RangeFilesMenu :paths="…" /></template>`.

## Change

1. `unreviewedPaths` + shared predicate in `rangeFolderSums.ts`; tests: unmarked and `changedSinceReview` included,
   `reviewed` excluded; list order vs tree order differ on a fixture where they do (e.g. `b.ts`, `a/x.ts`); empty.
2. `FileList.vue` `menu` slot; `RangeFilesMenu.vue` and its SSR/mount test (disabled state, the label words); words.
3. Wire into `RangeApp.vue`.
4. `ui/AGENTS.md`: one line under the Reviewed marks paragraph naming `RangeFilesMenu.vue`, `unreviewedPaths`, the
   `menu` slot.

## Acceptance

- `pnpm -C frontend typecheck`, `lint`, `fmt:check`, `test` clean; `just web-unused` clean.
- WebKit fixture `just app-session start-fixture --name cu --range-case review --reviewed seeded --size 1280x800` (or
  the fixture's actual seeded-marks argument): ⋮ visible right of the toggle; click → menu with one item; click the item
  → clipboard text (read it back on the private display, e.g. `xclip -o -selection clipboard`, or the page's
  `navigator.clipboard.readText` in a test-only read) equals the unreviewed paths in list order; toggle to tree → tree
  order; menu closed after the copy, focus on ⋮. Keyboard: focus ⋮, Enter opens, ArrowDown/Enter copies, Escape
  closes. Shots dark and light, menu open. If every file can be marked in the fixture, the item shows disabled.
- `just mutants HEAD` (report killed/survived for `rangeFolderSums.ts`).

## Skills

`skill://vue-conventions`, `skill://ts-conventions`, `skill://verification`.
