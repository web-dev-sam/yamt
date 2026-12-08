# Request — review mode without filters, its words on the button, the person picker, Dock/menu start, AI in Settings

Owner, 2026-12-08 (session 64). Details by the orchestrator as owner (OR13), the owner may veto. Base: main
`243c897c`. Proposed plan §2 #209 (parts A, B, E; amends #165) and #210 (part D; amends #108, #144, #41's no-argument
start). Part C is a defect.

## Owner's words

- "if I set review mode to person X it should NOT set "ready" filter, NOT set reviewer filter"
- "sort icon should be removed but its tooltip should be the tooltip of the review mode button that currently says
  "review mode""
- "in the discussion list when I change "whose discussions", it doesnt update"
- "when I press "im dock behalten" on mac or on linux add to my OS menu bar, I should be able to reopen my last opened
  project in MR mode (--ai should instead be a toggle in the settings thats off by default and is saved across
  restarts)"
- "the dicussions button should come to the right of "merge requests" title in the row above"

## Part A — review mode sets only the order

1. Picking a person (Me or anyone) in the review-mode menu sets only the review order for that person. The Reviewer
   filter, the Draft choice, every other filter and the search keep what they were (was: Reviewer = that person,
   Draft = ready, every other filter off; plan #165 `reviewing`).
2. Unchanged: the menu's people, the order itself (rule 3 of `request-mr-review-mode.md`), the order kept through
   filter edits, Clear filters ending review mode, the order remembered per repository, the button only with
   "Discussion details: Load fully".
3. A stored entry from before keeps its Reviewer and Draft as stored (they are the user's filters now); no migration.

## Part B — no sort icon; its words on the review-mode button

1. The sort icon beside the filters is removed.
2. The review-mode button's tooltip and accessible name: "Review mode" while review mode is off; while on, the sort
   icon's words of today (for whom and how, with the "still loading" part); when a shown row's discussions failed to
   load, the failure words the icon showed, and the button's icon takes the error colour the sort icon had.

## Part C — "Whose discussions" updates the discussion list (defect)

1. In the discussion list (the Discussions button's view), picking a person in "Whose discussions" at once re-sorts
   the entries for that person and updates the header's count line, the picker's name and picture, and each entry's
   turn words. Today nothing visibly changes.
2. Cause unknown: reproduced first (a test that fails before the fix), then fixed at its root.

## Part D — Dock / app-menu start opens the last project's merge requests; AI becomes a Settings switch

1. yamt remembers the last project (repository) a window opened: a merge window, a range window, or a merge-request
   page that found its project. Stored in the app's data folder, shared by every yamt process.
2. Starting yamt from the macOS Dock ("Keep in Dock") or from the Linux desktop's app menu / pinned taskbar entry opens
   that project's merge-request page, as `yamt --mr` started inside that folder would.
3. Nothing remembered yet, or the folder is gone or no longer a repository: a window still opens (a Dock click never
   ends in nothing) and says why; the design picks the existing screen closest to this.
4. A terminal start without arguments keeps today's behaviour (resolve the merge in the current folder).
5. Settings gets a switch for the AI agent, off by default, stored in the settings file and kept across restarts.
   While on, every window behaves as started with `--ai` today (range windows answer review comments; the
   merge-request page's changes windows get it).
6. The switch replaces `--ai` and `YAMT_AI` (owner: "instead"): both are removed from parsing and the help text;
   `--ai` becomes an unknown argument.

To be measured by the design: how a Dock/menu start is told apart from a terminal start on macOS and Linux (arguments,
working folder, the deb/AppImage desktop entry's `Exec` line, the bundle's launch); whether turning the switch on or off
can reach already open windows cheaply or applies to windows opened afterwards (then Settings says so); where the
last project is written and read; Windows: the same rule only if it comes free.

## Part E — the Discussions button moves into the title row

1. The Discussions button sits in the page's top row, right of the "Merge requests" title (was: in the filter row).
2. Unchanged: its words, icon, pressed state, disabled rule, tooltip, and focus returning to it after "Back to list".

## Acceptance

- A: core and page tests: a pick leaves Reviewer, Draft and the other filters as they were, sets the order; Clear
  filters ends it. B: page test: the button's tooltip/name for off, sorted, loading and failed; no sort icon. C: a test
  that failed before the fix. E: the button in the header. D: Rust tests for the start rule and the last-project store;
  the Settings switch stored and read back; `--ai` refused as unknown.
- WebKit fixture, dark and light: A, B, C, E as written. Real app: D on Linux (desktop entry start → last project's
  merge-request page; first start → the window that says why; switch kept across a restart).
- `just check` passes.

## Non-goals

Other sort choices; turning review mode off other than by Clear filters; a project picker or recent-projects list;
Windows start-menu behaviour beyond what comes free; changing what the AI agent does.
