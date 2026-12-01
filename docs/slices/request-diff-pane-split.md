# Request — the diff windows' two columns resizable like the merge window's three panes

Settled with the owner on 2026-12-01 (session 61); details by the orchestrator as owner (OR13), the owner may veto.
Extends plan §2 #84 (the merge window's split) to the compare window (#93–#97) and the range window (#103–#106).

## Owner's words

- "Make the diff views two column panes resizable like in the conflict 3-way split"

## Rules

1. **Divider.** In the compare window (`CompareView.vue`) and the range window (`RangeView.vue`) the boundary
   between the left and the right column is dragged with the pointer, as each of the merge window's two dividers
   (#84): the header-row cell above the strip carries the three dots and the separator role, and every point of the
   strip that no wave join takes starts a drag too (`col-resize` cursor). A drag changes the two columns' widths, the
   strip keeps its width and moves along; the press keeps its grab point.
2. **Limits.** No column narrower than the merge window's minimum (220 px); with less than two minimums the columns
   are equal. A narrower window keeps the shares.
3. **Reset.** A double-click on the divider (both presses on it) gives two equal columns.
4. **Shares, remembered.** The left column's share of the two columns' width (strip excluded) is one value for both
   diff windows (orchestrator, boring option: one fact, one place; the merge window's three-pane split stays its
   own), kept in the window storage (`ui/windowStorage.ts` `storedValue`, key `yamt.panes.diff`); every file and tab
   shows it, also ones opened later, and it survives a restart. Anything stored that is not a valid share → equal
   columns.
5. **Unchanged during and after a drag**: the locked scroll, the strip's waves and bands, wave clicks, the range
   window's thread boxes following their column, the since-review view and the one-sentence states (no columns, no
   drag), the find bar, no text selected, the keyboard where it was, scrolling no slower. The merge window's and the
   choice view's dividers behave as before.

## Acceptance

WebKit fixture pages (compare: `--diff-case`; range: `--range-case review`, threads seeded) and the real app (`yamt
--diff` on two files, `yamt --diff=<range>` on `scripts/range-repo.sh`): dots on the divider in dark and light;
dragging changes both columns, the strip keeps its width to the pixel and follows; 220 px holds; a double-click
gives equal columns; another tab/file shows the same split, the other diff window too; after a restart the split is
the same; the range window's thread boxes follow the dragged column; the merge window's dividers unchanged; `just
check` passes.

## Non-goals

Keyboard resizing; a split per file or per window kind; collapsing a column by dragging; sharing the value with the
merge window's three panes; resizing the header rows.
