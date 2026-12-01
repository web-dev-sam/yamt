# Verify diff-pane-split — final pass

Request `docs/slices/request-diff-pane-split.md` (acceptance); plan §2 #203. Feature commit `f1d018b5` plus the docs
commit after it. Read-only recipes; no mutation run.

## A. Gate

`just check` (map-check included).

## B. WebKit fixtures, 1280x800, dark and light

Through `just app-session` (`drag`, `click --double`, CSS/box reads, `shot`):

1. Compare (`start-fixture --diff-case words`): three dots in the header cell between Left and Right; drag the
   divider "Left and Right widths" +150 → left +150 px, right −150 px, strip 40 px wide and moved +150 px; drag the
   bare strip −100 → same rule; drag far right and far left (`--dx` +460 / −1000 from equal columns; a drag ending
   outside the 1280 px viewport fails and leaves the WebDriver pointer pressed, #2614) → the narrower column is
   220 px; double-click → equal columns (±1 px), stored `{"left":0.5}`; drag, reload → split kept.
2. Range (`start-fixture --range-case review --threads seeded`): on a two-column file the same drag; an open thread
   box's left edge and width follow its column; another file shows the same split; a sentence file (`config`) shows
   no separator and stores nothing; a split set on the compare page shows here (same storage).
3. Merge (`start-fixture`, default case): both dividers drag, stop at 220 px, double-click gives thirds; the merge
   split (`yamt.panes.split`) is untouched by the diff drags above.

## C. Real app

1. `yamt --diff` on two text files (`start-app` with a fresh home): drag the divider; close and start again with the
   same home → same split.
2. `yamt --diff=<range>` on `scripts/range-repo.sh` with the same home: the split from C1 shows; drag, double-click
   reset works; scrolling locked across both columns after the drag.

## Evidence

Boxes before/after for each drag, stored values, shot paths, `just check` summary line.
