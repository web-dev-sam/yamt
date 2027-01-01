# Changelog

All notable changes to yamt are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project
adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.8.0] - 2027-01-01

### Added

- The merge request list can show one person's recent activity. Pick a person and a time range (last 1–4 weeks,
  1–3 months, or the last N days) from the new activity button next to review mode. Every merge request in the list
  where that person did something in that time gets a yellow dot. Hover the dot to see what they did there, newest on
  top: commits, comments and replies, resolved threads, approvals, ready or draft, edits, and reviewer, assignee or
  label changes. Click a comment to open it on GitLab. The choice is remembered per repository, and Clear filters
  leaves it on.

## [0.7.10] - 2026-12-22

### Added

- Each merge request in the list has a button that copies its source branch name.

## [0.7.9] - 2026-12-08

### Changed

- The review-mode button spins while the review order still waits for merge requests' discussions.

## [0.7.8] - 2026-12-08

### Added

- Starting yamt from the Dock (macOS) or the app menu (Linux: the `.deb`, or an AppImage integrated with
  AppImageLauncher) opens the merge requests of the last repository a yamt window opened. Before any project is
  remembered, or when that folder is gone or has no GitLab remote, the window opens on its files and says why.
  `yamt --last-project` does the same from a terminal. A click while yamt is already open brings it forward.
- Started from the macOS Dock, yamt asks your login shell for its `PATH`, so glab, git and language servers are
  found as in a terminal.
- Settings → "AI agent" turns the AI on or off (off by default). The choice is kept and applies to windows opened
  afterwards.

### Changed

- Picking a person in review mode now only sorts the list for that person; the Reviewer, Draft and other filters
  and the search stay as they were.
- The review-mode button's tooltip now says how the list is sorted, or why it could not be; the separate sort icon is
  gone. When a merge request's discussions could not be read, the button's icon turns red.
- The Discussions button moved to the page's top row, right of the "Merge requests" title.
- A window started with `--mr` outside a GitLab repository now says why its merge-request page did not open.

### Removed

- The `--ai` option and the `YAMT_AI` variable: the AI is the Settings switch now, and `--ai` is refused as an
  unknown argument.

## [0.7.7] - 2026-12-07

### Added

- Hovering a merge request's conflict icon now also shows how many lines Resolve conflicts would show you as added,
  removed and in conflict, and lists up to five conflicting files ("and N more" beyond them; files that are not text
  are counted apart). When yamt cannot count them, the hover says why: it is still merging, the branch changed since
  GitLab last looked, the remote could not be reached, git is too old, and so on.

### Changed

- Clear filters on the merge-request page now also empties the search field, and shows whenever a filter is set or
  the search has text.
- The messages of Resolve conflicts, Continue and a refused Show Diff no longer stay as a line under the merge
  request. They appear as toasts in the bottom-right corner, naming the merge request, with a × to close them. A
  refusal closes itself after 5 seconds, any other message after 2 seconds. A newer message for the same merge
  request replaces its toast, and at most four are shown.

### Fixed

- The library yamt uses to read JSON is updated to a version that closes two published security advisories.

## [0.7.6] - 2026-12-03

### Added

- The diff window's Files heading has a ⋮ menu whose "Copy unreviewed paths" copies the paths of every file not yet
  marked Reviewed, one per line, in the order the list or tree shows them.
- `yamt '--diff=!12'` (or `yamt --mr=12`, which needs no quotes) opens merge request !12's changes window from the
  terminal, as clicking it on the merge-request page does. Add `--unreviewed` to print instead the paths of its files
  not yet marked Reviewed, one per line in list order; a file changed since you marked it counts as not reviewed.

## [0.7.5] - 2026-12-01

### Added

- The two columns of the diff windows can now be resized like the merge window's panes: drag the dotted handle above
  the strip or the strip itself, double-click it for equal columns. Neither column gets narrower than 220 px, and
  the split is remembered across files, both diff windows and restarts.

### Changed

- Holding Shift while typing in a text field now changes only that field's own box: a comment box you type in turns
  Queue into Send, while the other boxes keep Queue and the minus icons of the merge-request filters stay hidden.
  The folder line counts in the diff window's tree no longer flash while you type capitals.

## [0.7.4] - 2026-11-25

### Added

- In the diff window, a comment or reply box's main button is now Queue: one press adds the comment and queues it
  as a GitLab draft, ready for Send to GitLab. Holding Shift turns the button into Send, which adds, queues and sends
  that one comment right away, leaving the rest of the queue as it is.
- A merge request's changes window names what it shows: its title bar reads `!13 Fix login  feature → dev  +120 −34`,
  and a line above the files shows the number, the title, the source and target branches as labels and the whole
  diff's added and removed lines in green and red. Diff windows started by hand show their two names and totals too.
- The diff window's file list heading shows the added and removed lines still left to review, in grey, next to the
  list/tree button; files marked Reviewed drop out of it.

### Changed

- The box's former Comment button is now Note: it keeps the comment in yamt only (Ctrl/Cmd+Enter, as before).
- Post on one of your notes queues it at once instead of opening a box; only an AI answer opens the "Text to post"
  box, whose button is Queue too (Send with Shift held).
- The diff window's column headers name the branches instead of full commit ids: the left reads "dev where feature
  branched off" with its short id, the right "feature" with its short id. A merge request from a fork shows
  `namespace:branch`, or "(fork) branch" when GitLab does not show the fork.
- The file or tab list and search hide on Settings, the merge request list and the server log, in every window, and
  come back as they were on the files screen.
- A folder's added and removed line counts in the diff window's tree show only while Shift is held; file rows keep
  theirs.
- After Reviewed in the diff window, or Mark resolved, Keep, Delete or Take in the merge window, the next file is the
  next one in the order the file list shows: the list's order in list view, top to bottom in tree view.

### Fixed

- Two libraries yamt uses, for web addresses and for cookies, are updated to versions that close two published
  security advisories.

## [0.7.3] - 2026-11-20

### Added

- In the diff window's file tree, a folder shows the reviewed check too once every file inside it, at any depth, is
  marked reviewed; a file changed since its review keeps the folder unmarked.

## [0.7.2] - 2026-11-20

### Fixed

- The merge-request page no longer shows a merge request with real conflicts as conflict-free: the local check now
  uses git's full merge on every git version (git 2.50.1's quick mode was measured reporting a conflict as clean),
  and reads merge attributes only from the target branch, never from your checkout or personal git settings.

## [0.7.1] - 2026-11-19

### Added

- A "Reviewed" button in each file's header of the diff window (`yamt --diff=<a>..<b>`) marks the file reviewed and
  shows the next file not yet reviewed; the file list marks reviewed files with a check, and the header counts
  "N of M reviewed". The marks are remembered per review — the two branches or commits by name, or the merge request
  when it was opened from the merge-request page — in yamt's data folder, so they survive a restart, a new commit
  that leaves the file alone and a rebase.
- A reviewed file that changed since its review is marked with a refresh icon and opens showing only what changed
  since: the version you reviewed on the left, today's on the right, no threads. "Review from start" forgets the mark
  and shows the whole change again.

## [0.7.0] - 2026-11-05

### Added

- `@` completion while writing a reply in a merge request's thread and in the range window's "Text to post" box: the
  merge request's people show at once (author, assignees, reviewers, approvers, the thread's writers), GitLab's
  project search follows as you type; Up/Down, Enter/Tab or a click writes `@username `, Escape closes only the list.
- A "Discussions" button on the merge-request page shows every open discussion of one person across the listed merge
  requests — whose turn first, then the ones they started, wrote in or review, newest first — with the first comment,
  who wrote since, and the whole thread inline to answer or resolve. Pick another person from its menu; filters and
  search still apply; the discussions load while the view is open whatever "Discussion details" says.

### Changed

- A thread's Preview shows a plain comment at once, drawn by yamt exactly as GitLab draws it; a comment with
  anything GitLab adds (a reference, a mention, an emoji, a link, an image, a task box, HTML, math, a diagram) still
  goes to GitLab's preview.
- GitLab's login and the project are checked once per repository while yamt runs instead of before every action, so
  every merge-request action is about a second faster. A lost login or a missing project is noticed by the action
  that meets it ("not logged in" as before), and the page's Refresh and the discussions box's reload button check
  both again.
- A discussion waiting on the merge request's author names the author ("Dmitri Volkov's turn") instead of "Author's
  turn".
- A row's discussions button is drawn purple, as the turn words are, when at least one of its open discussions waits
  for you (or for review mode's reviewer).
- Escape no longer closes the merge-request page; Back (a click, or Enter/Space on it) does.
- Review mode sorts by the soonest due date first, then the most discussions waiting for the reviewer, then the fewest
  discussions the reviewer wrote in; a row keeps its place while its discussions box or thread is open and moves when
  they close.

### Fixed

- A table column aligned in Markdown (`:---:` centred, `---:` right) shows aligned in merge-request descriptions,
  comments and a thread's Preview, as on GitLab's page; it showed left-aligned before.

## [0.6.9] - 2026-11-04

### Added

- Merge-request discussion threads: in a row's discussions box, a Shift tap over a discussion opens its whole thread
  beside the box, each comment as GitLab renders it, with your pending review comments. From there you can reply, add
  a review comment, resolve or unresolve the thread and submit your review, with a Write / Preview switch (GitLab's
  own preview). The box gains a reload button; a thread you resolve stays marked "Resolved" until the box closes.
- Images in descriptions and comments keep the size GitLab gives them, never wider than the panel.

### Changed

- Whose turn a discussion is now reads every comment and GitLab's mentions: "Your turn", "Author's turn", "<name>'s
  turn", "Waiting for an answer" or "Open", and review mode's order counts a discussion waiting on the author.

## [0.6.8] - 2026-11-04

### Added

- Adding and removing assignees and reviewers from the merge-request page: in a row's people box, the add button
  beside "Assignees" or "Reviewers" opens a search over the GitLab project's people (you and the people already on
  the page are offered before typing); a pick adds that person on GitLab at once. Each person's "More" menu holds
  "Remove assignee" / "Remove reviewer". The row shows what GitLab answered; when GitLab did not make a change (GitLab
  Free keeps one assignee and one reviewer) or refused it, the box says so in one sentence. A row whose box is open
  stays on the list until the box closes, even when the change takes it out of the filters.
- A merge request's description in a floating panel: the info button after a row's approvals opens it, freshly
  read from GitLab each time, formatted as GitLab shows it — headings, lists, task lists (shown, not clickable),
  tables, code blocks in yamt's code colours, quotes, collapsible sections, images and GitLab's references. Links
  (http and https) open in the browser; other addresses only show in their tooltip. Images uploaded to gitlab.com
  load with your GitLab login; images on other sites, and uploads on a self-managed GitLab, load without it (so a
  private self-managed project's uploads show their caption). The description never runs code or loads anything but
  its images. Escape, the close button, a click outside or a second click on the button close it.
- A merge request's linked epics, issues and commits, one hover away: the links button after a row's info button
  opens a box listing, under "Epics", "Issues" and "Commits", everything its description links to or references on
  the same GitLab server, each once, with its title and "Closed" when it is closed; a thing GitLab does not show you
  says "Not found or no access". A click opens the line in the browser; an issue with a parent epic or issue has a
  button that opens that parent. The box asks GitLab the first time it opens, and again after Refresh.

### Fixed

- Screen readers read a line of the open-discussions box with spaces between the person, the age and the excerpt,
  instead of one run-together word.

## [0.6.7] - 2026-11-03

### Added

- Whose turn it is in a merge request's open discussions: hovering or focusing a row's discussion count opens a box
  that says how many wait for you ("1 of 2 waits for you") and lists each open discussion — yours to answer first, the
  newest first — with the last commenter's picture and name, when they wrote, "Your turn" or "Waiting for an answer",
  where it is ("Overview" or `file.ts:12`) and the first lines of the comment as plain text. A click on a line opens
  that comment on GitLab. Settings → "Discussion details" chooses when yamt reads them: "Load fully" (default, right
  after the list), "Load lazily" (on the first hover of a count) or "Off" (only the count, as before); a choice
  applies at once.
- Review mode on the merge-request page: the "Review mode" button after the filters picks a reviewer — you or anyone
  the list names as a reviewer — and shows that person's ready merge requests in the order to review them: due ones
  where it is their turn in a discussion first, then those with the fewest discussions waiting on the author. Rows
  move as each merge request's discussions arrive. A sort icon says whose review the list is sorted for, or which
  merge request's discussions could not be read (the list then keeps its usual order). The discussions box then speaks
  for that reviewer ("Anna Berg's turn"). The choice is remembered with the filters; Clear filters ends it. Review mode
  needs Settings → "Discussion details" set to "Load fully"; switching away turns it off and keeps the filters.
- The merge-request page says how old its list is, left of Refresh: "just now", "3 minutes ago", in the rows' words,
  updated every minute; hovering it gives the time it loaded (`14:32`, or `03.11.2026, 14:32` on another day). A
  refresh keeps the old age until the new list has arrived, and a failed refresh keeps it.
- `yamt --mr` opens the compare window with the merge-request page already open (`--diff` is implied);
  `yamt --diff=<range> --mr` opens the range window on its page. Without a GitLab remote the window opens on its
  files as before.
- `YAMT_AI=1` in the environment makes every start behave as with `--ai`; unset, empty or `0` leaves it off.

## [0.6.6] - 2026-11-03

### Added

- Merge-request rows for reviewing. Each row starts with the author's picture ("Author: <name>" on hover) and shows
  its first label in GitLab's colour with "+N" for the others (hover for them), and the assignees and reviewers as one
  stack of pictures. Pictures come from the project's GitLab, through `glab`, or from Gravatar for people who uploaded
  none; a picture that cannot load shows the person's initials. Hovering the stack lists assignees and reviewers with
  each review's state (review requested, reviewed, approved, changes requested), and beside a reviewer who already
  reviewed, "Re-request review" asks GitLab to request that review again. The approvals count's hover lists who
  approved.
- Due dates on merge requests, kept only on this computer per repository: set, change or clear one from the row's
  calendar button, in yamt's own calendar (weeks from Monday, full keyboard use) or by typing the date day first.
  Dates always read day-month-year (`03.11.2026`). The row shows the date and the days left ("Due today",
  "7 days left", "1 day overdue" in red). Rows with a due date come first, the soonest on top; the rest follow newest
  first.
- Exclude filters: Shift+click on an assignee, reviewer or label value filters it out ("Assignee: not Me"); while
  Shift is held each value shows a minus icon. Filters stored by an older yamt still read.
- Search in the merge-request list: the field left of the filters keeps the rows whose title contains the text (any
  case), and the merge request whose number appears anywhere in it (`!1234`, `#1234`, a pasted merge-request link).
  It works together with the filters; Escape empties it.
- A failed CI job's log inside yamt: with the pointer over a failed job in the CI box (or keyboard focus on it), one
  press of Shift opens the job's log to the left of the box, scrolled to its last line, coloured as on GitLab's job
  page and readable in every theme. A search field at the top highlights every match (any case), counts them
  ("3 of 17") and steps with Enter and Shift+Enter, starting from the last match. The search text is remembered per
  job name, for every merge request and across restarts. Logs over 500 KB show their last 500 KB, as GitLab's page
  does, with a link to the whole log. Each log is read from GitLab once per run; Escape closes the log, a second
  Escape the CI box.

### Changed

- The merge-request filters open on hover and close shortly after the pointer leaves; their values are sorted by
  count, with "Me" and "None" first.
- Every hover text on the merge-request page is yamt's own tooltip, shown after a short delay.
- A failed job's hover text names the Shift key: "Open the log of <name> on GitLab. Shift: show the log here".
- The merge-request list decides each open row's conflicts by merging the two commits GitLab shows on the user's
  machine, in the background, after GitLab's answers appear. A stale "has conflicts" or "still checking" from GitLab
  is corrected without opening the merge request, and a row GitLab calls mergeable that does conflict shows "Has
  conflicts". A clean merge GitLab has not fully checked yet reads "No conflicts (checked locally). GitLab has not
  checked the rest yet", with a dashed check icon. Branches, the working tree, the index and `FETCH_HEAD` are never
  touched; only missing commits are fetched, by name. Each pair of commits is merged once per run. Without a network
  or with git older than 2.38 every row keeps GitLab's answer.

### Fixed

- A merge request whose diff is empty shows "+0 −0 · 0 files" instead of no size.

## [0.6.5] - 2026-10-31

### Added

- A review thread can cover a range of lines: press a line number in the changes window and drag to another line,
  in the same column or across to the other side, as on GitLab. The lines are tinted while you drag, while the new
  thread is being written and while the pointer is over its box; the box sits under the range's last line and its
  header names the range (`src/board/board.ts:201-204`, or `-200 to +204` across both sides). A press without a drag
  still starts a one-line thread; Escape during a drag cancels it. Collapsed unchanged lines never hide a range's
  lines. A range is sent to GitLab as a multi-line comment.

### Changed

- The review threads file moves to format 2 at its first change after this version; an older yamt then refuses
  that file by name and leaves it untouched.

## [0.6.4] - 2026-10-31

### Changed

- `yamt --diff --ai` keeps `--ai`: a merge request's "Show Diff" then opens its changes window with "Ask AI" on each
  thread. Without `--ai`, nothing changes.

## [0.6.3] - 2026-10-31

### Added

- A click on a merge request's row in the merge-request page opens it on GitLab in the system browser (anywhere on
  the row except its buttons and CI box); its title is reachable with Tab and opens on Enter or Space. A GitLab
  installed under a sub-path (`https://host/gitlab`) keeps it in the address.
- Each row of the merge-request page shows the size of its latest version (`+120 −40 · 6 files`, the counts green
  and red) and one icon for GitLab's merge status: ready, has conflicts, needs rebase, blocked (the hover names why:
  draft, unresolved discussions, approvals, pipeline, …) or checking. A merge request with conflicts shows "has
  conflicts" even when something else blocks it too; the hover lists the rest.
- "Resolve conflicts of !12" on a row with conflicts: yamt fetches the merge request's branch and its target, checks
  the branch out in your own checkout (creating it, or fast-forwarding it when it is only behind), merges the target
  into it without committing and opens the merge window. It refuses, changing nothing, while tracked files have
  uncommitted changes, while git is in another operation, when the fetch fails, or when your local branch has
  commits GitLab's does not. Forks' merge requests are not supported.
- Committing such a merge asks "Push feature/x to GitLab?" (Push / Keep Local); a push is never forced, and a
  rejected one keeps the commit local. Abort puts the checkout back as it was before the resolve — the branch you
  were on, a branch yamt created deleted, a branch it fast-forwarded moved back — even after yamt was closed in
  between, and lists anything it could not put back.
- While such a merge is unfinished, its row offers "Continue merging" (it reopens the merge window), and every other
  row's Resolve waits.

### Changed

- A merge-request row is two lines, like GitLab's list: the title, then `!12 · created … ago` and the size, muted.
  The whole row shows the hand cursor; over one of its buttons only that button is highlighted.
- The row's button that opens the changes is "Show Diff".
- The merge-request page's filters show an icon before their names (a person for Assignee and Reviewer, a tag for
  Label), and All / Drafts / Ready sit at the right end of the filter row.
- Opening a merge request's changes no longer adds "Opened !N in a new window." under its row; only a refusal is
  shown there.

## [0.6.2] - 2026-10-30

No change to the app since 0.6.1. The merge-request overview's tests now also pass on macOS and Windows, and the
macOS release is built on macOS 15 (GitHub retires its macOS 14 machines on 2026-11-02).

## [0.6.1] - 2026-10-30

### Added

- The GitLab project's open merge requests in the compare (`--diff`) and range (`--diff=…`) windows: in a repository
  with a GitLab remote, a merge-requests button left of the gear opens a page in place of the window's content, as
  Settings does; Back or Escape returns.
  - Newest first, up to 500; each row shows the title, `!iid`, "created … ago", the open discussions, the approvals
    and the CI status. Hovering the CI icon lists only the failed jobs, allowed-to-fail last; a click on a job opens
    its log on GitLab in the system browser.
  - Filters on Assignee, Reviewer and Label (checklists with counts, "Me" and "None" first, one click each) and Draft
    (All · Drafts · Ready); "12 of 40 merge requests"; remembered per repository.
  - A button on each row fetches the merge request's commits (no branch, checkout or working-tree change) and opens
    its latest version in a new range window, lined up with the merge request for comments.
  - glab missing, logged out, or GitLab unreachable: one sentence on the page, with what to do.

## [0.6.0] - 2026-10-30

The 0.6 line as a release: everything in 0.6.0-beta.1 and 0.6.0-beta.2 below, with no change since 0.6.0-beta.2.

## [0.6.0-beta.2] - 2026-10-29

### Added

- Review a commit range: in the tree view every folder shows the sum of its files' `+n −m`, subfolders included; a
  binary file adds nothing, and a folder holding only such files shows none.
- Review a commit range: unchanged lines collapse behind the merge window's wavy line, across both columns and the
  strip between them; each click on the wave shows more of them (4 more lines next to the changes, then 8 more, then
  the rest). A "Collapse unchanged fragments" button after Previous/Next turns it off and on; it is the same remembered
  choice as the merge window's. A line with a comment thread is never hidden, and a search match in hidden lines
  shows them.
- Search every file of the merge window and the range window: Ctrl/Cmd+Shift+S (rebindable, "Toggle search") shows a
  search above the file list, as VS Code's search view; again hides it, and the query and results stay for the run.
  - It looks in every pane in full; a match on lines that line up shows once, with an icon per pane that holds it.
  - Match Case, and one toggle per pane under the box to show only some panes' findings.
  - Results grouped per file, each group closes and opens; a finding or a group can be dismissed, and Enter in the box
    brings them back.
  - A click opens the file at the finding, selected, a collapsed stretch around it shown; a pane icon goes to that pane.
  - The results follow edits, disk changes and the next stop of an operation; at most 20,000 rows.

### Changed

- The AI in a range thread (`--ai`):
  - "Thinking and steps" is at most 20rem tall and scrolls inside, so a long turn no longer pushes the thread down;
    while open it follows the newest text, keeps your place once you scroll up and follows again at the end. An
    edit's diff inside it is at most 16rem, so it shows whole.
  - Ask AI and Stop moved from the thread's header to its bottom row: Comment, Ask AI (Stop while the AI works),
    Cancel, shown on every thread, so asking again needs no scrolling up.
  - Ask AI sends what you typed in one step: the text is added as your comment, then the AI is asked. With nothing
    typed it sends your comments since its last answer, as before. On a line's new thread it adds the thread and asks.

### Fixed

- The merge window: turning collapsing on from far down the Result now keeps the Result's place with the other panes
  lined up; before, the Result could jump and a side pane stay where it was.
- Both windows: after a find or a jump to the end, every pane stays lined up, including when one lands far from the
  lines already drawn.

## [0.6.0-beta.1] - 2026-10-27

### Added

- Review a commit range: `yamt --diff=<a>...<b>` (or `<a>..<b>`) in a repository opens the changes between two
  commits.
  - The changed files on the left, as GitLab lists them: added, modified, deleted, renamed, with `+n −m`; binary,
    too large and submodule changes named instead of shown.
  - Each file's two versions side by side, read-only, with the compare window's colours and word marks.
  - One window per repository and commit pair; a second one is refused, naming the open one.
- Comment threads in the range window, as in GitLab: hover a line number to start a thread on that line; reply,
  collapse and reopen; a count per file. Threads are kept per repository and commit pair.
  - "Post" queues a message for GitLab; "Send to GitLab (n)" sends the queue as pending comments of your merge
    request's review through `glab`, enabled only while the merge request shows exactly this diff; a refused comment
    stays queued with GitLab's reason; a message already among your drafts is never posted twice.
  - Your own comments can be edited or deleted until they are sent to GitLab; sent ones stay as they are.
- `--ai`: each thread can "Ask AI". The AI (`omp acp` by default) answers in the thread, working in a temporary
  checkout of the right-hand commit, never in your own folder.
  - Its answer shows as Markdown; its thinking and steps (reads, searches, commands and their output, edits as diffs)
    open under it, live while it works. Stop interrupts it; a failure says what went wrong, with Retry.
  - Each thread is its own conversation and comes back when the same range opens again.
  - Closing the window removes a checkout the AI did not change; otherwise it asks "Keep the AI's changes?", with
    Keep Changes as the preferred answer.
  - Settings gains an AI section with `--ai`: the agent command and the First message template.

## [0.5.1] - 2026-10-24

### Added

- Eight new themes in Settings → Theme, each an editor's default dark and light theme in that editor's own colours:
  WebStorm 2026.2 Islands Dark/Light, VS Code 1.143 Dark 2026/Light 2026, Zed 1.25 One Dark/One Light and Atom 1.60
  One Dark/One Light. yamt's own Dark (still the default) and Light look as before.
  - Every colour is the editor's own value, with its source recorded next to it: window, panels, text, selection,
    line numbers, find matches, problems, notices, the minimap's slider and the code's syntax colours, including
    italic or bold words where the editor's theme sets them.
  - Code is coloured in more kinds than before (variables, parameters, types, operators, punctuation, control
    keywords, …), so each editor's distinctions show.
  - Added, changed and removed lines and conflicts use the editor's own diff, merge and conflict colours; conflicts
    stay purple only in yamt's themes.
  - Panels take the editor's shape: WebStorm's rounded islands, VS Code's rounded cards with a thin border, Zed's and
    Atom's flat panels divided by one thin line.
  - A switch recolours every open file, the compare window and the window's background at once; the next start opens
    in the chosen theme with no flash of another.

## [0.5.0] - 2026-10-23

### Added

- `yamt --diff` opens a compare window for any two texts, no repository needed: type or paste into the left and right
  columns and the differences show with the merge window's colours, word marks and bands, updated as you type, with
  both columns scrolling together. A second `yamt --diff` while one is open says so and exits.
  - **Format** lays out JSON and XML in both columns, keeping keys, numbers and entities exactly as written; a column
    that does not parse says which line, and Ctrl/Cmd+Z undoes a Format.
  - A **language** drop-down: "Auto" recognises JSON, XML, HTML, PHP and scripts with a `#!` line; any language yamt
    highlights can be picked.
  - **Tabs** in the left panel: "+" adds one, a double-click renames it, × closes it (asking first when it holds text);
    Ctrl/Cmd+B hides the panel.
  - Tabs, their names, texts and languages and the shown tab are kept between runs, also after a crash.

### Changed

- The operation tag at the bottom of the file list (MERGE, REBASE, …) shows what git is doing, how far it got and the
  commit message in yamt's own tooltip the moment the pointer is on it, instead of the system's late tooltip.

### Fixed

- On Linux, pasting no longer crashes yamt when the clipboard cannot be read — the program that copied has quit, nothing
  was ever copied, or it does not answer. Such a paste now pastes nothing (a fault in the system's web engine,
  WebKitGTK 2.54). A middle-click pastes the selected text everywhere, as in other Linux programs.

## [0.4.2] - 2026-10-22

### Added

- A gray tag at the bottom of the file list names what git is doing — MERGE, SQUASH MERGE, REBASE, CHERRY-PICK,
  REVERT or PATCHES (`git am`); hover it for what is applied onto what, how far a sequence is ("Rebasing feature
  onto main · 2 of 5") and the full commit message.
- **Continue** (Continue rebase / cherry-pick / revert / applying patches, Commit merge for a merge) right after Mark
  resolved: once every file is resolved it runs git's own continue with git's prepared commit message and shows the
  next stop's conflicts without a restart; when git finishes, yamt closes with status 0. It asks first about unsaved
  edits and about a step that rewords or squashes a commit. Continue and Abort also sit in the header of files without
  a toolbar (binary, deleted on one side) and of a stop without conflicts.
- Continuing, skipping or editing in a terminal while yamt is open: when the window gets focus yamt shows where git
  stopped next, with a notice when unsaved edits of the old stop were dropped.
- With git's `rerere` on, a file git filled in with a resolution you recorded before is marked "remembered" in the file
  list instead of being staged: it opens with that resolution and both sides' changes for review, and Mark resolved
  stages it without asking about its conflicts.

### Changed

- During a rebase your own commit is on the left ("Local (yours)") and the commit the rebase builds on on the right,
  so your work is always on the left; staging, Take, Keep and Delete follow the panes, and the file on disk keeps git's
  conflict order.
- The right pane names what a revert undoes ("revert of 9b8e7d6 Add cache") and the patch `git am` applies.
- Abort works for every operation git records — merge, squash merge, rebase, cherry-pick, revert and `git am` — with
  git's own abort; its label and question name the operation and what is lost. A conflict git keeps no record of (a
  `git stash pop`) has neither Continue nor Abort.
- Closing the window while git continues or aborts waits until git is done; it is refused from the window meanwhile.

## [0.4.1] - 2026-10-20

### Added

- Language servers found in a repository can be switched off in Settings → Language servers, each with its own
  switch. A server switched off stops at once, its problems leave the Result, and it is not started again in that
  repository, also after a restart, until it is switched back on.
- One "Servers" button in the header holds every language server: its drop-down lists each one with its state, and
  choosing one opens its menu as before. A pin icon next to each puts that server's own button in the header; nothing
  is pinned at first, and pins are remembered per repository.
- The three panes can be resized: drag the strip between Local and Result, or between Result and Remote (or the line
  above it). Only the two panes next to it change; no pane gets narrower than 220 px. A double-click makes the three
  panes equal. The split is the same for every file, the binary and deleted-file views included, and is remembered
  across restarts.
- Three dots on the file list's edge and between the panes show where to drag.

### Changed

- The file list keeps the width you dragged it to across restarts; a double-click on its edge gives the starting width
  again.
- The header no longer shows one button per language server; they sit in the "Servers" drop-down unless pinned.

## [0.4.0] - 2026-10-18

### Added

- Abort merge: an icon button right after Mark resolved, hidden at first; show it from the toolbar's right-click
  menu. During a `git merge` it runs `git merge --abort` after one question. Every resolution and save is lost,
  the repository goes back to how it was before the merge, and yamt closes with status 1. If git refuses, its
  message shows and nothing changes. Not offered for a rebase, cherry-pick, revert or squash merge.
- Holding Alt (Option on macOS) shows a minimap of the Result at the window's right edge, over the right pane: the
  Result's code in its syntax colours, collapsed lines as one row, language-server errors and warnings on its left
  edge (errors over warnings) and every change still waiting on its right edge (conflicts in the conflict colour). A
  box marks the part on screen; a long file's minimap scrolls along. Clicking a line brings it to the middle of the
  Result, dragging the box or scrolling over the minimap scrolls; the cursor, the selection and the keyboard stay
  where they were. Releasing Alt, pressing another key or leaving the window hides it.

### Changed

- The toolbar's right-click menu remembers each button you decided, shown or hidden, so a button added later keeps
  its own starting state; choices made before carry over.

### Fixed

- The focus ring of a button or menu item reached by keyboard is in the theme's primary colour instead of the
  system's focus colour (blue on Linux).
- Problems from language servers are underlined with a visible squiggle; on Linux the wavy line was drawn flat.
- Settings lists wrap long text onto the next line instead of cutting it off or pushing it out of view: a long
  file-type list no longer hides the language server's command, and many shortcuts on one keymap action no longer
  squeeze its name.
- A jump far down a file in one go (from the top, to a part not drawn yet) lands where it was sent; on Linux the
  panes stopped about halfway and the other panes followed the wrong place.

## [0.3.2] - 2026-10-15

### Added

- Resting the pointer on a removal bar in the left or right pane shows the code that side removed, as a code block
  in the panes' font and syntax colours. It can be scrolled, selected and copied; removed whitespace alone shows as
  `·`, `→` and `↵`. It closes when the pointer leaves, or when that side's change is applied or ignored.

### Changed

- Removal bars are wider (4 px) with room on each side, and the dark theme has new colours; the native window's
  dark background matches them.

## [0.3.1] - 2026-10-15

### Added

- Language servers for more languages. Besides oxlint, oxfmt, TypeScript and eslint, yamt now finds Biome,
  rust-analyzer (Rust), gopls (Go), ruff, ty, basedpyright and pyright (Python), Phpactor or else Intelephense
  (PHP) and clangd (C and C++) in the repository's projects, and `.vue` files get TypeScript's problems when
  the project has `@vue/typescript-plugin`. The same once-per-repository question starts them. Phpactor shows
  the project's own PHPStan, Psalm, PHP-CS-Fixer and phpcs problems when the project has the tool and its
  config. Ctrl+S also formats with Biome, rustfmt, gofmt, ruff, clang-format (with a `.clang-format`) and
  PHP-CS-Fixer or phpcbf.
- A server the project uses but that is not installed shows "Not installed" with the command for that
  language's own installer: the project's package manager, uv, Poetry or PDM, rustup, `go install`, or
  Phpactor's download. A found server that stops while starting (rustup's `rust-analyzer` without the
  component) shows the same steps.
- Settings → Language servers → "From the list" fills in the command and file types of a known server, Deno
  and bash-language-server included.

### Changed

- yamt also looks for a server's program in the project's `.venv` and `vendor/bin` folders, and after the
  PATH in `~/go/bin`, `~/.cargo/bin`, `~/.local/bin` and Composer's global folder, so servers installed with
  `go install`, pipx or `uv tool` are found when yamt is started from the desktop.
- A server added by hand whose command is a known server's (for example `ruff server`) gets that server's
  name, settings and formatting rule.

## [0.3.0] - 2026-10-14

### Added

- Ctrl+B (Cmd+B on macOS) hides and shows the file list, from anywhere in the window; the merge view
  takes its room. The key is listed in settings as "Toggle file list" and can be changed there.
- A button at the right of the file list's "Files" header shows the files as a tree, as VS Code's
  Source Control view does: folders first, a chain of single folders on one row, every folder open at
  first and the shown file's folders opened when it changes, folder icons from vscode-icons. Pressing it
  again shows the flat list. The choice is remembered after a restart.
- The left pane's header names what is checked out, as the right one names what is merged in:
  "Local (yours): main", or the commit's short id and subject when no branch is checked out (during a
  rebase), with the full commit message on hover.
- Lines no change touches are collapsed behind a wavy line across all three panes and the space between
  them, as in WebStorm's merge window: 4 lines stay visible next to each change, and each click on the
  wave shows 4, then 8 more lines next to each change, then the rest. Hovering the wave thickens it;
  finding text in hidden lines shows them, and a Delete, Backspace or cut on the wave line shows lines
  instead of removing hidden ones.
- A "Collapse unchanged fragments" button in the toolbar (third, after the arrows) turns the collapsing
  off and on for every opened file; turning it back on hides every run again as when the file opened. The
  choice is remembered across restarts, and the toolbar's right-click menu can hide the button.
- Ctrl+S (Cmd+S on macOS) saves the Result to the file on disk without marking it resolved: git still lists
  the file as conflicted until "Mark resolved". Changes still waiting are written as git wrote them: a
  conflict as its conflict markers, a one-sided change applied, so no side is lost and yamt finds those
  conflicts again next time. A dot at the right end of the Result header shows unsaved work; undoing back
  to the saved text clears it, and closing the window asks only when something is not saved. The key can
  be changed in settings ("Save").
- Reset now brings back the file as it was when this run of yamt opened it, so saves made in earlier runs
  stay.
- Language servers: yamt finds oxlint, oxfmt, TypeScript and eslint in the repository's projects and asks
  once per repository whether to start them. Their problems underline the Result as you type, with the
  message on hover. Ctrl+S formats first, with oxfmt or an added server that formats (as one undo step,
  never touching changes that still wait). Left of the settings gear, each server's state; its menu has
  Start, Stop, Restart and Show log.
  A server that needs a separate package (typescript-language-server for TypeScript 5 and 6,
  vscode-langservers-extracted for eslint) shows "Not installed" with the install command for the
  project's own package manager and a Copy button; yamt starts it when you come back to the window.
  Other servers can be added in Settings → Language servers. yamt ships no language server.

### Fixed

- Ctrl+X with nothing selected cut two lines instead of one in the result pane on Linux.
- The wavy line now meets the curves between the panes on its middle line at every window width and
  screen; before, it met them up to 3 px off.

## [0.2.0] - 2026-10-13

### Added

- Keyboard focus in the side panes: click a side or one of its changes (an outline shows which), then
  Enter or Space applies the change, Backspace, Delete or x ignores it, Up and Down move between the
  changes still waiting on that side, Left and Right switch sides (onto the other half of the same
  conflict when it is still waiting). After a decision the next waiting change is focused; when a
  side has nothing left, the other side takes the keyboard. Ctrl+scroll (Cmd+scroll on macOS) over a
  side steps through its changes.
- Ctrl+Z / Ctrl+Shift+Z / Ctrl+Y (Cmd on macOS) undo and redo from anywhere in the window, not only
  in the result pane.
- Ctrl+right-click (Cmd+right-click on macOS) on a highlighted change in a side pane ignores it.
  Ctrl+click and Ctrl+right-click also work on the thin bar of a change with no lines on that side.
- Ctrl+click (Cmd+click) on a conflict's apply arrow also ignores the other side; on its × it also
  takes the other side. Holding Ctrl (Cmd) when releasing a drag over several icons does the same
  for every conflict it covers. The icons' hover hint names the shortcut. One undo step either way.
- Previous change / Next change arrows in the toolbar move through the changes still waiting on the
  side that has the keyboard, like Up and Down there; with no side focused, the left side takes the
  keyboard first.
- A settings gear at the right end of the toolbar opens a settings page in place of the open file;
  Back returns to the file exactly as it was.
- Settings: a **Dark** / **Light** switch (Light follows WebStorm's Islands Light; conflicts stay
  purple), and every yamt keyboard shortcut — apply, ignore, next/previous change, left/right side,
  undo, redo, find, find next/previous, close find, indent, outdent. Per action, as in WebStorm's
  Keymap: add a key, change or remove one, remove all, or reset to the defaults; a key another
  action already uses asks before moving it. Changes act at once in every open file.
- Settings are kept per user in `~/.config/yamt/settings.json` (`~/Library/Application
  Support/yamt/settings.json` on macOS), holding only what you changed. The settings page can point
  yamt at another file — an existing one is used, a missing one is created — and yamt picks up edits
  made to the file whenever its window gets focus. A broken file is reported and never overwritten.
  The window opens in the saved colours from its first frame.
- Right-click the toolbar to show or hide its icon buttons (previous/next change, apply all from the
  left or the right, undo, redo) from a menu with a check mark per button. Their keys keep working,
  and yamt remembers the choice for every file and after a restart.
- Windows: a per-user installer (`yamt_<version>_x64-setup.exe`, no admin rights). Needs Git for
  Windows (`git.exe` on the PATH); WebView2 comes with Windows 10 and 11. Code text keeps ClearType
  edges at fractional display scaling (125–175 %). Untested: repositories with `core.autocrlf=true`.
- Settings → **Antialiasing** (Linux): **Subpixel** (default) draws code text with coloured
  subpixel edges like WebStorm's, whatever the desktop's own font setting; **Greyscale** draws it
  grey. Takes effect the next time yamt starts.

### Changed

- The dark look follows WebStorm's Islands Dark: darker panes (#191A1C), the file list and the open
  file as rounded panels on a lighter frame, notices as rounded boxes; syntax and change colours are
  unchanged.
- The toolbar's Undo and Redo buttons start hidden (right-click the toolbar to show them);
  Ctrl+Z / Ctrl+Shift+Z / Ctrl+Y (Cmd on macOS) still undo and redo. Ctrl+Shift+Y no longer redoes.
- Code lines are 20 px apart (were 18.2): every line now starts on a whole screen pixel, so line
  spacing no longer alternates, at 100 %, 125 %, 150 %, 175 % and 200 % scaling.

## [0.1.0] - 2026-10-11

### Added

- `yamt` (or `yamt --repo <path>`) opens every conflicted file of a stopped `git merge`, `rebase` or
  `cherry-pick` in one window; with nothing to merge it says so and exits without a window.
- Three panes per file: your side on the left, theirs on the right, the result in the middle,
  starting from the common base; bands connect each change to its place in the result.
- Per change: an arrow applies it, a × ignores it; press and drag over several to apply or ignore
  them at once (one undo step); Ctrl+click (Cmd+click on macOS) on a highlighted change applies it;
  changed words are marked inside changed lines.
- Toolbar: **Mark resolved** first (blue once nothing is left), apply all non-conflicting changes
  from the left or the right, undo, redo, and a count of what is left in the file.
- The result pane is an editor with syntax colours, Tab / Shift+Tab indent and outdent, undo and redo.
- Ctrl+F (Cmd+F) finds text in the pane you clicked, with a match count.
- **Mark resolved** writes the result, stages the file and opens the next unresolved file;
  **Reset**, next to "Result", brings the conflict back.
- The right pane's header names what is merged in: the branch, or the commit and its subject.
- A file deleted on one side and changed on the other shows the changed side with its changes, with
  **Keep** and **Delete**; other files the editor cannot show (binary, symlinks, submodules) get a
  choice between the two sides.
- The file list keeps every file of the merge with git's view of its state (also after a `git add`
  elsewhere) and an icon for its type; drag its edge to resize it; work in an unfinished file is kept
  when you switch files, and files you are not looking at cost nothing while you scroll.
- The file on disk is the truth: when a conflicted file changes outside yamt (before it starts, or
  while you are in another window), a file with no conflict markers left, or deleted, is staged and
  marked resolved; a file with markers left shows the disk text with only the conflicts still marked.
  yamt never overwrites a change it has not shown: unsaved edits in that file are dropped, and a
  notice names the file.
- Scrolling keeps up with the screen on large files (thousands of lines, hundreds of changes).
- Closing asks before throwing away unsaved work, and exits with 0 when every file is resolved and
  1 otherwise. A window whose page has stopped responding closes on the second close request.
- On Linux with an NVIDIA driver, the app switches off WebKitGTK's DMABUF renderer itself.
- Releases for Linux (AppImage, `.deb`) and macOS (`.dmg`, unsigned).

[Unreleased]: ../../compare/v0.8.0...HEAD
[0.8.0]: ../../compare/v0.7.10...v0.8.0
[0.7.10]: ../../compare/v0.7.9...v0.7.10
[0.7.9]: ../../compare/v0.7.8...v0.7.9
[0.7.8]: ../../compare/v0.7.7...v0.7.8
[0.7.7]: ../../compare/v0.7.6...v0.7.7
[0.7.6]: ../../compare/v0.7.5...v0.7.6
[0.7.5]: ../../compare/v0.7.4...v0.7.5
[0.7.4]: ../../compare/v0.7.3...v0.7.4
[0.7.3]: ../../compare/v0.7.2...v0.7.3
[0.7.2]: ../../compare/v0.7.1...v0.7.2
[0.7.1]: ../../compare/v0.7.0...v0.7.1
[0.7.0]: ../../compare/v0.6.9...v0.7.0
[0.6.9]: ../../compare/v0.6.8...v0.6.9
[0.6.8]: ../../compare/v0.6.7...v0.6.8
[0.6.7]: ../../compare/v0.6.6...v0.6.7
[0.6.6]: ../../compare/v0.6.5...v0.6.6
[0.6.5]: ../../compare/v0.6.4...v0.6.5
[0.6.4]: ../../compare/v0.6.3...v0.6.4
[0.6.3]: ../../compare/v0.6.2...v0.6.3
[0.6.2]: ../../compare/v0.6.1...v0.6.2
[0.6.1]: ../../compare/v0.6.0...v0.6.1
[0.6.0]: ../../compare/v0.6.0-beta.2...v0.6.0
[0.6.0-beta.2]: ../../compare/v0.6.0-beta.1...v0.6.0-beta.2
[0.6.0-beta.1]: ../../compare/v0.5.1...v0.6.0-beta.1
[0.5.1]: ../../compare/v0.5.0...v0.5.1
[0.5.0]: ../../compare/v0.4.2...v0.5.0
[0.4.2]: ../../compare/v0.4.1...v0.4.2
[0.4.1]: ../../compare/v0.4.0...v0.4.1
[0.4.0]: ../../compare/v0.3.2...v0.4.0
[0.3.2]: ../../compare/v0.3.1...v0.3.2
[0.3.1]: ../../compare/v0.3.0...v0.3.1
[0.3.0]: ../../compare/v0.2.0...v0.3.0
[0.2.0]: ../../compare/v0.1.1...v0.2.0
[0.1.0]: ../../releases/tag/v0.1.0
