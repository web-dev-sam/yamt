# Request — Shift typed in a text field changes only that field's own box

Settled with the owner on 2026-11-25 (session 60); details by the orchestrator (OR13) where marked, the owner may veto.
Recorded as plan §2 #202; amends #200's "Shift typed in a text field counts too" and #198 rule 3's "the window's
shared Shift state" for the boxes that are not being typed in.

## Owner's words

- "when I have focused an input dont make shift cause visual changes unrelated to the input being written into (when
  user writes the diffs of the sidebar flash in/out, that shouldnt happen)"

## Rules

1. **A text field has focus** when the focused element is a `textarea`, a text-like `input` (not a checkbox, radio,
   button, range or colour input) or an editable element (`isContentEditable`) (orchestrator).
2. **While a text field has focus, held Shift changes nothing outside that field's own box.** The diff window's folder
   `+a −r` stay hidden; another comment or reply box's Queue stays Queue; the merge-request filter's Shift hint stays
   off.
3. **Its own box still follows Shift.** The comment or reply box being typed in turns Queue into Send while Shift is
   held, as today; so does an AI answer's "Text to post" box being typed in (orchestrator: the button belongs to the
   field).
4. **No text field focused:** every Shift effect as today (folder sums, every box's Send, filter hint).
5. What a press does is unchanged: a Shift+click still sends (the click's own Shift), whatever the labels showed.

## Non-goals

Shift taps (a double tap opening a panel: a tap needs Shift alone, which typing does not give); keyboard shortcuts;
the merge window's editor keys.

## Acceptance

- Diff window, typing in a new comment box: holding Shift shows Send in that box only; the sidebar's folder totals
  stay hidden, another open reply box keeps Queue. Focus out of the field (click the diff): Shift shows the folder
  totals and every box's Send.
- Merge-request list, typing in a text field: the filter's Shift hint does not show; with no field focused it does.
