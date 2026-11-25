# Smoke — shift-in-text-field

Request `docs/slices/request-shift-in-text-field.md`; slice `shift-in-text-field-web` (`b30d171e`). Real WebDriver key
actions (`keyDown`/`keyUp` `\uE008` on the session's endpoint), real clicks; dark and light.

1. **Fixture, new box vs reply box** (`just app-session start-fixture --name sf --range-case review --threads seeded
   --gitlab linedUp`, tree view, `src/board/board.ts`): open a reply box and a new comment box; type in the new box,
   hold Shift → that box Send, the reply box Queue, every folder row's `RangeCounts` `visibility: hidden`; release.
   Click the diff text, hold Shift → both boxes Send, folder sums visible.
2. **AI answer's Post box** (#2607; restart with `--ai`): ask AI in a thread that also has an open reply box; on the
   answer press Post, type in the "Text to post" box, hold Shift → the Post box's button Send, the thread's reply box
   Queue, folder sums hidden.
3. **Merge-request list** (`start-fixture --name sfm --diff --mr list --open-mr`): open a filter menu; focus "Search
   merge requests", hold Shift → no minus hint; focus nothing (body), hold Shift → the hint shows.
