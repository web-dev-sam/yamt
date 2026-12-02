# CopyUnreviewedBoundary

Agent output (`agent://CopyUnreviewedBoundary`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-02T21-01-30-430Z_01a2388f-fdbe-7633-94b9-2bd42c5fae5e/CopyUnreviewedBoundary.md), collected 2026-12-02T21:14:02.113Z.

{
  "verdict": "fail",
  "checked": [
    "Ownership: the 8 changed source/doc files are all in the brief's Owned list. The .omp/run note, patch and mutants files are orchestrator artifacts.",
    "Boundaries: RangeFilesMenu.vue imports only vue, ~icons, ../ipc log and ui siblings, with no store, root or lsp import (PM9). FileList's `menu?()` slot is optional and sits right of the toggle; the merge window is unchanged.",
    "Contract: unreviewedPaths(files, marks, mode) = sidebarOrder filtered then mapped to path; join is in the menu. RangeApp has one computed plus #menu (VU16). The menu follows CompareLanguagePicker; watch(openFor) clears `failed` on close.",
    "Deviations accepted: no Teleport (WebKit shot shows the menu unclipped); aria-disabled keeps the item focusable and copyUnreviewed returns early; isLeftToReview is also used by reviewedFolders; the log carries a count, not paths.",
    "Words are in rangeText.ts with no separator characters (VU18). RangeFilesMenu follows VU2 script order. The vi.mock comment is CP1 with a source, same as MergeRequestDiscussionsBox.test.ts:27.",
    "Dead weight: each new export has an importer. copyOrSelect and useDropdownMenu are reused, not copied. No one-caller wrapper added."
  ],
  "findings": [
    {
      "file": "frontend/src/ui/rangeFolderSums.ts",
      "line": 7,
      "severity": "block",
      "rule_id": "TS11",
      "problem": "isLeftToReview repeats rangeReviewed.ts:53 isReviewed, the marks owner's predicate (state.md row 67); RangeView.vue:79 has a third inline copy. Next-file, count and toggle read one copy, folder marks, heading total and copy list another, so the rule is not in one place as the brief and note claim.",
      "fix": "Export isReviewed from rangeReviewed.ts; use it in rangeFolderSums.ts (negated) and RangeView.vue:79; delete isLeftToReview. The fix round must add rangeReviewed.ts and RangeView.vue to Owned."
    },
    {
      "file": "frontend/src/ui/rangeFolderSums.ts",
      "line": 43,
      "severity": "should",
      "rule_id": "principles-2",
      "problem": "`const done = !isLeftToReview(...)` followed by `if (!done)` makes the reader undo two negations to see which branch opens a folder; nothing else gets harder as the app grows.",
      "fix": "Name the local after the predicate, `const left = isLeftToReview(marks, id)` (or `isReviewed` after the block fix), and branch on `if (left)` without negation."
    },
    {
      "file": ".omp/skills/project-map/state.md",
      "line": 49,
      "severity": "should",
      "problem": "The brief asks for doc lines beyond ui/AGENTS.md in deviations_from_brief; the note has none. Row 49 still names only FileList and next-file as listMode readers (RangeApp's unreviewedPaths now reads it) and tree.md lacks RangeFilesMenu.vue, so map-check fails until the docs keeper finds both.",
      "fix": "Hand the docs keeper two lines: RangeApp `unreviewedPaths` as a listMode reader in state.md row 49, and RangeFilesMenu.vue beside rangeFolderSums.ts in tree.md:287."
    },
    {
      "file": "frontend/src/ui/RangeFilesMenu.vue",
      "line": 42,
      "severity": "nit",
      "problem": "The log field `paths` holds a number, so a reader of the log expects path text; nothing gets harder as the app grows.",
      "fix": "Rename the field to `count` (`{ count: props.paths.length }`)."
    }
  ]
}
