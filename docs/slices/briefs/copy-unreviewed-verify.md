# Verify copy-unreviewed — final pass

Request `docs/slices/request-copy-unreviewed.md` (acceptance); plan §2 #204. Feature commit(s) of `CopyUnreviewedWeb`
plus the docs commit after them. Read-only recipes; no mutation run.

## A. Gate

`just check` (map-check included).

## B. WebKit fixture, 1280x800, dark and light

`just app-session start-fixture --range-case review` with seeded marks (the fixture's reviewed-marks argument):

1. The Files header shows ⋮ right of the list/tree toggle; the merge fixture (`start-fixture`, default case) and the
   compare fixture (`--diff-case words`) show no ⋮.
2. Click ⋮ → a menu with one item "Copy unreviewed paths". Click it → menu closes, focus on ⋮; the clipboard (read on
   the private display, e.g. `xclip -o -selection clipboard`) holds exactly the paths of the files without a
   "reviewed" mark, one per line, no trailing newline, in list order. A "changed since review" file is in the list.
3. Toggle to tree view, copy again → same set, tree order (the order "next file" walks).
4. Keyboard: focus ⋮, Enter opens, ArrowDown to the item, Enter copies; Escape closes an open menu.
5. Mark every remaining file Reviewed → the item is disabled with the title "Every file is reviewed".

## C. Real app

`yamt --diff=<range>` on `scripts/range-repo.sh` with a fresh home: mark two files Reviewed, copy → the clipboard
holds the other files' paths in sidebar order.

## Evidence

Clipboard text per step, shot paths (menu open, dark and light), `just check` summary line.
