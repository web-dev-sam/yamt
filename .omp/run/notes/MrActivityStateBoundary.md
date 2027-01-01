# MrActivityStateBoundary

Agent output (`agent://MrActivityStateBoundary`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-31T21-12-25-171Z_01a2cdf2-6753-73bc-b30e-c504e70edacf/MrActivityStateBoundary.md), collected 2026-12-31T23:34:19.254Z.

{
  "verdict": "fail",
  "checked": [
    "Ownership: every changed source file is in Owned or an approved deviation (discussionWriters, mergeRequestActivityQueue.ts, activityOf). No .vue, mergeRequestsShown.ts or mergeRequestFilters.ts touched.",
    "Fences: core activity.ts imports only ./filters and ./stored (PM3). ui activity files import only ../ipc, ../mergeRequests, vue and @vueuse types (PM2, PM10). Only tauriMergeRequests.ts calls commands.readActivity.",
    "Contract matches the brief. Accepted: ActivityWhat rename; reviewFrom exported instead of personFrom (reuse, no copy); count types as named consts (no-magic-numbers); the fixture answers on every script (required by the type).",
    "Cache ownership: all queue.cache writes go through mergeRequestActivityQueue.ts (emptied, send). The choice is written only by chosen and turnActivityOff. status, line, entries are derived. state.md rows go to the docs keeper.",
    "Accepted: no loading kind; a person change empties at the next send (loadsOf's username guard, which also covers me arriving). discussionWriters gives the same result as the person view's old derivation.",
    "activityPeople and the person view's people both call the one discussionWriters (brief step 4), so the writers rule exists once."
  ],
  "findings": [
    {
      "file": "frontend/src/ui/mergeRequestActivity.ts",
      "line": 90,
      "severity": "block",
      "rule_id": "vision-2",
      "problem": "viewerOfChoice repeats core viewerOf's rule (no choice or Me → me, a person whose username is me → Me) in ui/, and chosenUsername (line 82) derives the same person a third time. If the rule changes, the activity's person and the review mode's viewer would disagree.",
      "fix": "Split core viewerOf into a shared viewerNamed(review, me, name: (username) => string) in discussions.ts. Export activityViewer(choice, me) from core activity.ts built on it (name = choice.name ?? username), and derive the queue's username from that one viewer."
    },
    {
      "file": "frontend/src/ui/mergeRequests.ts",
      "line": 112,
      "severity": "should",
      "problem": "The comment says viewReplaced is 'set once by createMergeRequests', but personViewOf writes it and activityOf then wraps it, so a list refresh reaching the activity depends on the spread order at line 267. state.md's 'set once by personViewOf' is now false too, and the next hook would add another link to the chain.",
      "fix": "Let personViewOf and activityOf return their rowsReplaced, and set state.viewReplaced once in createMergeRequests by calling both. Otherwise reword the comment to say personViewOf sets it and activityOf wraps it."
    },
    {
      "file": "frontend/src/ui/mergeRequestActivity.ts",
      "line": 208,
      "severity": "should",
      "rule_id": "vision-2",
      "problem": "rowsReplaced reads the queue's cache.value.username to re-empty it. So a refresh's reset rule lives outside the cache's owning file, and answering 'what changes the cache' means reading both files.",
      "fix": "Export a refreshed(queue) from mergeRequestActivityQueue.ts that empties under a new generation for the cache's person, call it here, and stop reading asks.cache in mergeRequestActivity.ts."
    }
  ]
}
