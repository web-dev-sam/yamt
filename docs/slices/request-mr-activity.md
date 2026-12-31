# Request — merge-request list: one person's recent activity as a dot on each row

Owner, 2026-12-31 (session 67; finding #2704). Owner's answers in the session's form; details by the orchestrator as
owner (OR13), marked "(orchestrator)", the owner may veto. A design may refine a detail it names, never reopen a
rule. Base: main `cc3472d2`. Proposed plan §2 #212. Facts with `path:line` and GitLab sources:
`.omp/run/notes/PlanScoutPersonActivity.md`.

## Owner's words

> I want a way to more easily see updates on a maintainer/developer (their MRs, where they added commits or replied
> to any discussions (not only mine)). […] The update of a defined timeline like (last X days, last week, last
> 2/3/4 weeks, last 1/2/3 months)

Answers:

- Projects: only this repository's GitLab project.
- Merge requests: only open ones, like the list.
- Layout: "In the MR list it shows the MRs of the current filters with a yellow status circle pin thing that if you
  hover over it, it shows the changes related to that MR that the user made chronologically as a timeline where top
  is newest. The circle ping thing is a small circle with a circle of same color but more opacity behind it, like a
  status icon or something like that. Anyways, it should be obvious that it represents updates of some kind. Dont
  label it, that space would be wasted. Test headless and make screenshots for me to see"

## Rules

1. **No new page.** The merge-request list stays as it is, with its filters and search; activity shows on its rows.
2. **Choosing whose activity and how far back** (orchestrator). One icon button in the filter row (Lucide
   `activity`), next to review mode, no text. Its menu: the people the Discussions view's menu offers ("Me" first,
   then by name, typing narrows), and the range: 1 week, 2 weeks, 3 weeks, 4 weeks, 1 month, 2 months, 3 months, and
   "Last [N] days" with a number field (1–365). A first pick starts at 1 week. An "Off" item ends it. While on, the
   button shows pressed and its tooltip names the person and the range ("Activity of Anna Berg, last 2 weeks").
   Remembered per repository like the filters; Clear filters leaves it alone (it filters nothing). The range counts
   back from now (last 2 weeks = the last 14 × 24 hours).
3. **The dot** (owner). A row on which the chosen person did anything in the range gets a yellow status dot: a small
   solid circle with a larger, more transparent circle of the same yellow behind it. No label, no count. Static, no
   animation (orchestrator: scrolling cost, plan #51). One fixed place on the row, so rows without a dot keep their
   columns aligned (orchestrator; the design picks the place). Light and dark themes each get their yellow.
4. **The hover box** (owner). Hovering the dot opens a box, like the row's other hover boxes, with that person's
   activity on that merge request in the range as a timeline, newest on top. Header: picture, name, range. Each
   entry: what they did, how long ago (exact `DD.MM.YYYY, HH:MM` on hover), and an icon per kind. Kinds
   (orchestrator; the design measures which GitLab can give): opened the merge request; added commits (count and the
   commit titles); a comment or reply in any discussion, also threads started by others and resolved threads (its
   first lines, the place `file:line` or "Overview", a click opens it on GitLab in the browser); resolved or reopened
   a thread; approved or revoked; marked ready or draft; edited title or description; changed reviewers, assignees or
   labels.
5. **Which rows.** Only rows the list shows (filters and search applied), only this project. A filter or search
   change shows dots for the new rows without asking again for rows already read (orchestrator).
6. **Loading and failure** (orchestrator, as review mode, plan #209). While answers are still coming the button
   spins (`aria-busy`) and dots appear row by row. A failure: the button in the error colour, its tooltip says why;
   rows already read keep their dots. Refresh reads activity again with the list.

## To be measured by the design (unverified)

- The source: one person's events (`GET /users/:id/events`, `after` excludes the day, `DiscussionNote` replies
  possibly missing, push events name only the branch), against each listed merge request's notes including system
  notes ("added N commits", "approved", "marked as ready") read in batches like the discussions read
  (`crates/merge-requests/src/discussions*`), against both. Which source catches commits pushed to someone else's
  merge request, replies in threads, and fork merge requests. Cost for 3 months on a busy project (glab's 20 s per
  run, pages).
- Whether the existing discussions read can carry what the timeline needs or a separate read is cleaner (it drops
  resolved threads and system notes, and the times of middle comments, scout §3).
- Pictures and pages offered before the answer reaches the window (RK53).
- The fixture: `?mr=list` needs activity for several people across rows, every kind of rule 4, and entries just
  inside and just outside a range.

## Acceptance

Core tests: which entries fall inside a range (both ends, "Last N days"), newest-first order, a row without entries
has no dot. Rust against the fake glab: one person's activity for the listed merge requests arrives with every kind
the design keeps. WebKit fixture (`?mr=list`), dark and light, headless, with screenshots saved for the owner
(`.omp/run/shots/mr-activity/`): the menu, the list with dots on some rows, a hover box with a multi-kind timeline;
switching person or range changes the dots; Clear filters keeps it; reload keeps it. Real app on the fake glab: the
same. `just check` passes.

## Decided after the design (orchestrator, OR13; the owner may veto)

Design `briefs/mr-activity-design.md` option A (each shown row's notes with system notes plus label events, a
separate read; the discussions read unchanged).

- No "reopened a thread" entries: GitLab records no unresolve (measured, design §1).
- "Requested changes" is kept beside approved and revoked; "1 month" is the last 30 × 24 hours.
- Rows are read in list order, top first, dots filling in as answers arrive; a filtered list is fast, a full
  500-row list on a very busy project takes minutes. No reading by what is on screen.

## Non-goals

Other projects; merged or closed merge requests; a separate page or view; hiding rows without activity; several
people at once; notifications or live updates without Refresh; a count or label on the dot.
