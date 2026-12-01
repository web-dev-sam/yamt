# Slice diff-pane-split-web — the compare and range windows' two columns resized by their divider

Request `docs/slices/request-diff-pane-split.md` (rules 1–5, acceptance, non-goals). Extends plan §2 #84 (proposed
#203). Base: main (the commit carrying this brief). Shape given; no design round.

## Target

**Owned:** `frontend/src/ui/paneSplit.ts`, `paneSplit.test.ts`, `usePaneDividers.ts`, `usePaneDividers.test.ts`,
`PaneDivider.vue`, `MergeView.vue`, `ChoiceView.vue` (only the divider's label/props wiring), `CompareView.vue`,
`RangeView.vue`, `compareStore.ts`, `compareStore.test.ts`, `rangeStore.ts`, `rangeStore.test.ts`,
`frontend/src/ui/AGENTS.md` (all under `frontend/src/ui/`).

**Read-only:** everything else. `useColumnDrag.ts`, `ResizeDots.vue`, `PaneFrame.vue`, `windowStorage.ts`, the
editor (`frontend/src/editor/**`, thread hosts included) stay as they are; a needed change there goes to
`deviations_from_brief`. Doc lines beyond `ui/AGENTS.md` go in `deviations_from_brief` too.

**Non-goals:** request "Non-goals".

## Contract

- **The value** (one fact, one place, vision 2): in `paneSplit.ts`, beside `PaneSplit`, a two-column split — the left
  column's share of the two columns' width, strip excluded (e.g. `DiffSplit = { readonly left: number }`, equal =
  `0.5`). Stored with `storedValue` under `yamt.panes.diff`, same warn event as the merge split; valid only when a
  finite number with `MIN_SHARE ≤ left ≤ 1 − MIN_SHARE`, else equal. `createDiffSplit(storage?)` returns the value
  and its setter/reset like `createPaneSplit`.
- **Columns:** `compareColumns()` is replaced (clean cutover, no alias) by a function of the split building
  `minmax(min(220px, calc((100% − strip) / 2)), share×100 fr) <strip> minmax(…, (1 − share)×100 fr)` from the same
  `MIN_PANE_PX`, `FR_PER_SHARE`, `GUTTER_WIDTH.strip` constants `paneColumns` uses (no second copy of a number).
- **Drag math:** a pure function beside `dragged`: the two columns share their measured sum, each ≥
  `min(MIN_PANE_PX, sum / 2)`, the grab point kept (`dx` from the press). Unit-tested with asymmetric widths, both
  limits and a window narrower than two minimums.
- **Divider handle:** `usePaneDividers.ts` keeps one `accepts` rule (the handle itself or its direct `svg` child) and
  one press/reset shape for both the three-pane and the two-column divider; no copied handle. The merge window's
  `usePaneDividers(measure, split)` keeps its behaviour and tests.
- **One divider component:** `PaneDivider.vue` serves all four views; each label string is written once (today's
  "Local and Result widths" / "Result and Remote widths", new "Left and Right widths"); no second divider component.
- **Stores:** `compareStore.ts` and `rangeStore.ts` each spread `createDiffSplit()` once (like `createPaneSplit()` in
  `store.ts`); the views read and write it only through `useCompareStore()` / `useRangeStore()`. Fences PM7/PM9
  hold: neither imports `store.ts`.
- **Views:** in `CompareView.vue` and `RangeView.vue` the row-1 cell in column 2 becomes the `PaneDivider` (keeping
  its `border-b border-separator`), and the row-2 strip wrapper takes the same listeners and `cursor-col-resize`, as
  `MergeView.vue:236–291`. Grid columns from the stored split (`computed`), both views. A press while the columns
  are not shown (range sentence states, `isColumns` false) measures nothing and starts no drag.

## Change

1. `paneSplit.ts`: two-column value, storage, columns, drag math; tests.
2. `usePaneDividers.ts`: the shared handle for both divider kinds; tests.
3. `PaneDivider.vue` label wiring; `MergeView.vue`/`ChoiceView.vue` adjusted only as that requires.
4. Stores, then `CompareView.vue` and `RangeView.vue`.
5. `ui/AGENTS.md` "Resizing" paragraph (line 37): the diff windows' divider and `yamt.panes.diff`.

## Acceptance

- `pnpm -C frontend typecheck`, `lint`, `fmt:check`, `test` clean; `just web-unused` clean.
- WebKit fixtures at 1280x800 through `just app-session` (`drag`, `click --double`, CSS queries):
  1. compare (`start-fixture --diff-case <any two-column case>`): dots in the header cell dark and light; drag the
     header cell 150 px right → left column +150 px, right −150 px, strip width unchanged to the pixel and moved by
     150 px; drag on the bare strip works the same; drag far → the narrower column is 220 px; double-click → equal
     columns (±1 px); reload → the dragged split is kept.
  2. range (`start-fixture --range-case review --threads seeded`): the same drag; a seeded thread box's left edge and
     width follow its column; switch to another file → same split; the split stored by the compare page shows here
     too (same origin storage); a sentence-state file shows no drag.
  3. merge (`start-fixture`, default case): both dividers still drag and reset as before.
- `just mutants HEAD`; survivors reasoned in the output.

## Skills

`skill://vue-conventions`, `skill://ts-conventions`, `skill://verification`.
