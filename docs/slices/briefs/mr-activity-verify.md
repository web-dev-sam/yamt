# Final run — one person's activity on the merge-request rows

Request `docs/slices/request-mr-activity.md`; design `docs/slices/briefs/mr-activity-design.md`. Commits of
`mr-activity-rust`, the orchestrator's `just bindings`, `mr-activity-state`, `mr-activity-window` and the docs
keeper's. Read-only; fix nothing.

## Owned

`.omp/run/shots/mr-activity/**` (screenshots only). Everything else is read-only.

## Steps

A. **`just check`** (map-check, bindings-check, fences and palette included).

B. **WebKit fixture**, dark then light (yamt Light through the window's Settings), headless on the private display:
`just app-session start-fixture --name actv --diff --mr list --open-mr --size 1280x800`.

1. **Off.** The filter row shows the icon-only activity button after review mode (when shown) and before Clear
   filters. Its tooltip is "Show one person's activity". The rows have no dot slot.
2. **First pick.** Open the menu (click). It shows "Me" first, then the people by name, typing narrowing them; the
   range items; "Last [N] days" with its field. Pick Anna Berg: the button shows pressed and spins while reading
   (`aria-busy`). Then its tooltip reads "Activity of Anna Berg, last week" and the menu stays open. Dots appear on
   !640 and !636 only, and the other rows keep their columns aligned. Save `menu-<theme>.png` with the menu open and
   `list-<theme>.png` with it closed.
3. **The box.** Pick "Me" (sam). Hover !640's dot. The box shows the picture, "Sam Weller" or "Me" and "last week",
   then a newest-first timeline:
   - commits with titles and "and 2 more";
   - a comment on `src/board/card.ts:12` with its first lines;
   - a reply on Overview;
   - a resolve;
   - approved, revoked, requested changes;
   - ready, draft;
   - title, description;
   - reviewers, assignees;
   - labels.

   Each entry has its icon and an age, with `DD.MM.YYYY, HH:MM` on hover. A click on the comment logs
   `mergeRequests.fixture_page` for its note page. Save `box-<theme>.png`.
4. **Ranges.** Switch to 2 weeks: !638 gains a dot. Switch to "Last 3 days": !637 has a dot and !635 has none.
   Switch to 3 months: !630 has a dot and !629 has none. Switch back to 1 week.
5. **Failure.** Pick Dmitri Volkov: the icon turns to the error colour and the tooltip names !640 and why. Pick sam
   again: the dots come back.
6. **Clear filters.** Set a Reviewer filter, then Clear filters: the activity stays on and the dots stay on the shown
   rows. A filter change logs `mergeRequests.fixture_activity` only for rows not asked before.
7. **Reload.** Reload the page: the same person and range are back, and the dots come back.
8. **Off.** "Off" removes the slot. Reload: still off.

`just app-session stop --name actv`.

C. **Real app on the fake GitLab**: `just app-session start-app --name actr --diff --dir <repo> --glab mr-activity
--mr` (the repository as `mr-copy-branch-verify.md` used it).

- Pick sam with "Last 365 days": dots on the rows the scenario gives sam entries on (`tests/glab/README.md`'s
  `mr-activity/` bullet).
- Hover one: the kinds the scenario names. !107's failure makes the button the error colour, naming it.
- The scenario's times are fixed dates, so which rows a short range dots depends on today's date: check only that
  switching from "Last 365 days" to 1 week never adds a dot.
- A comment's click opens its page through the fake opener (`<session>/glab/opened.log`).
- Refresh reads the activity again: the glab log shows a second `MergeRequestActivity` call for the shown rows.
- Pick anna: the glab log shows her own calls, and her dots differ from sam's.

D. Report each step with verbatim evidence (commands, observed lines, the six screenshot paths under
`.omp/run/shots/mr-activity/`).
