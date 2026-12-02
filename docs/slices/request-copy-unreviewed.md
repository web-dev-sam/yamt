# Request — copy the files not yet reviewed, from a ⋮ menu in the diff window's Files header

Settled with the owner on 2026-12-02 (session 62); details by the orchestrator as owner (OR13), the owner may veto.
Extends plan §2 #196 (Reviewed marks) and #201 (sidebar order, "left to review").

## Owner's words

- "I want a button in review/diffmode on the left to copy a list of all changes (files), that have not been
  approved/reviewed yet. Hide it in a dropdown behind a three dot icon"

## Rules

1. **Where.** The range window (`yamt --diff=<range>` and a merge request's changes window, both `RangeApp.vue`): the
   Files header gets a three-dot button (Lucide `ellipsis-vertical`, the header's icon-button look) right of the
   list/tree toggle. It opens a menu (the app's `useDropdownMenu`, keyboard as every other menu). The merge and
   compare windows' Files headers are unchanged.
2. **One item: "Copy unreviewed paths".** It writes to the clipboard the path of every listed file whose mark is not
   "reviewed" — unmarked and "changed since review" files both count, the same rule as the heading's "left to
   review" total (#201) — one path per line, `\n` between them, no trailing newline, in the sidebar's order for the
   current list mode (`sidebarOrder`, the order "next file" walks). The path is the one the row shows (`RangeEntry.path`,
   a rename's new path, a deletion's old path). Collapsed folders do not matter.
3. **Nothing left.** Every file reviewed (or no files) → the item is disabled, its title says every file is reviewed.
4. **Feedback.** A successful copy closes the menu (focus back on the three-dot button), like any "Copy path" menu
   item. A failed clipboard write keeps the menu open, the item's label becomes "Copy failed" until the menu
   closes, and the failure is logged (`log.warn`).
5. **Unchanged:** the marks themselves, the counts, next-file order, every other window.

## Acceptance

WebKit fixture (`just app-session start-fixture --range-case review`, with seeded marks) and the real app on
`scripts/range-repo.sh` with two files marked: the ⋮ button opens a menu with the one item; clicking it puts exactly the
unreviewed paths on the clipboard, in list order in list view and tree order in tree view; a "changed since review"
file is included; all files marked → item disabled; keyboard (Enter on ⋮, arrows, Enter on the item, Escape) works.
`just check` passes; dark and light.

## Non-goals

Other menu items; copying reviewed files, counts, or diffs; the merge window's unresolved files; a "Copied" toast.
