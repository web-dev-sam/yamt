# Request — merge-request list: Clear filters empties the search, row messages as toasts, conflict numbers on hover

Owner, 2026-12-07 (session 63). Details by the orchestrator as owner (OR13), the owner may veto. Proposed plan §2
#207 (parts A, B; reopens request #2150's "not cleared by Clear filters" and the row reply line of #138–#143) and
#208 (part C, once the owner's answers are in).

## Owner's words

- "clear filters should clear the search input"
- "messages like "this checkout has uncommitted changes ..." should be toasts on bottom right that are dismissable,
  they become outdated atm and annoying"
- "On hover of a merge conflict icon it says "Has conflicts", on hover it should show how many
  additions/deletions/conflict lines exist"

## Part A — Clear filters empties the search

1. "Clear filters" (`clearAll`) also empties the search field's text, as × in the field does. Focus is not moved.
2. The button shows while any filter is set **or** the search has text (today: filters only).
3. Unchanged: review mode ends with Clear filters as before; the search is still never stored, kept through Refresh,
   emptied when the page is shown again.

## Part B — Row messages become toasts

1. The two lines a row draws under itself today — the reply of Resolve/Continue (`rowReplyText`, e.g. "This
   checkout has uncommitted changes to tracked files; commit or stash them first.") and the refusal of opening the
   changes (`openReplyText`) — no longer draw under the row. Each becomes a toast in the merge-request window.
2. Toasts stack in the bottom-right corner of the window, over the list (they never push content), newest at the
   bottom, at most four (a fifth drops the oldest). Each names its merge request (`!123` and the title, truncated)
   above the message, so it reads without the row.
3. Every toast has a × button (the window's existing dismiss label and icon). A refusal (`refused`, or any open
   refusal) uses the error colour and `role="alert"` and stays until closed. A success (e.g. "Merging main into
   feature in a new window.") uses `role="status"` and also closes by itself after 8 seconds.
4. A new message for the same merge request replaces that merge request's toast (no pile of stale ones).
5. Unchanged: the words of every message, the row's action button and spinner, the page-level problem bar and the
   list failure line, every other window.

## Part C — Conflict numbers on the conflict icon's hover

Waits for the owner's answers (asked 2026-12-07). Facts: the row's size (`sizeParts`, "+120 −40", GitLab's diff
stats) is already on every row; the local conflict check (`check_conflicts`, `Repo::merge_tree`) learns only
clean/conflicts today; a row only GitLab marks as conflicting (no local merge: old git, no remote, a moving head) has
no local data.

## Acceptance

- A: with a filter and a search text set, Clear filters empties both and the list shows every row; with only a search
  text, the button shows and empties it.
- B: in the WebKit fixture, Resolve on a row whose reply is a refusal shows a bottom-right toast naming the merge
  request, in the error colour, nothing under the row; × closes it; a second Resolve on the same row replaces it; a
  success toast closes by itself after 8 s; five messages on five rows leave four toasts. Dark and light.
- `just check` passes.

## Non-goals

Toasts in any other window; moving the page problem bar, the list failure line or any box's inline error into toasts;
a toast history; hover pausing the timer.
