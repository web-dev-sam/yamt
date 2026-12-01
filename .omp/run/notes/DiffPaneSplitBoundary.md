# DiffPaneSplitBoundary

Agent output (`agent://DiffPaneSplitBoundary`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-01T07-51-30-946Z_01a23096-5f82-777d-b3d9-1a6f4940bb94/DiffPaneSplitBoundary.md), collected 2026-12-01T08:07:54.369Z.

{
  "verdict": "pass",
  "checked": [
    "Ownership: all 12 changed files are in Owned; editor, useColumnDrag, ResizeDots, PaneFrame, windowStorage untouched; plan #203 matches (yamt.panes.diff, 1-99 % valid, min(220px, half), one PaneDivider).",
    "State: stores import only ./paneSplit (PM7/PM9 hold); one store per window (main.ts), so diffSplit has one owner, written only via setDiffSplit/resetDiffSplit from useDiffDivider.",
    "No copied decision: diffColumns reuses MIN_PANE_PX, FR_PER_SHARE, GUTTER_WIDTH.strip and a shared track(); compareColumns removed with no alias or caller left in frontend/src.",
    "One divider rule: handle<W> holds accepts and press/reset once for both handles; usePaneDividers(measure, split) unchanged; Boundary = Side | \"columns\", each label written once.",
    "Deviations accepted: merged ./settings imports, side->boundary rename, plain sentence-state cell, measuring in useDiffDivider (hosts typed like CompareHostRefs, so no VU13 drift); open risks match merge behaviour.",
    "No code comments added (CP); VU2 order holds in the views and PaneDivider; columns come from a computed in both views; ui/AGENTS.md cites useDiffDivider, DiffSplit, yamt.panes.diff, #203."
  ],
  "findings": [
    {
      "file": ".omp/skills/project-map/tree.md",
      "line": 281,
      "severity": "should",
      "rule_id": "PM6",
      "problem": "tree.md:281 and architecture.md:2311 still name the removed compareColumns, and architecture §5.1 has no diffSplit row. The deviation asks the docs keeper only for state.md and three tree lines, so these stale names can survive and send a reader to a gone function.",
      "fix": "Add to the docs-keeper hand-off: replace compareColumns with diffColumns(diffSplit) at tree.md:281 and architecture.md:2311, and add a §5.1 row for diffSplit (owner createDiffSplit, writers set/resetDiffSplit, key yamt.panes.diff)."
    },
    {
      "file": "frontend/src/ui/paneSplit.ts",
      "line": 33,
      "severity": "nit",
      "problem": "The diff code says \"two columns\" two ways: COLUMNS in diffColumns, HALF in EQUAL_DIFF_SPLIT and draggedDiff's floor. The merge code uses only PANES. Nothing gets harder as the app grows.",
      "fix": "Use 1 / COLUMNS for EQUAL_DIFF_SPLIT and total / COLUMNS for draggedDiff's floor, as EQUAL_SPLIT and dragged use PANES."
    }
  ]
}
