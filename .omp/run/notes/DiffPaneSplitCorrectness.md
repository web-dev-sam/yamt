# DiffPaneSplitCorrectness

Agent output (`agent://DiffPaneSplitCorrectness`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-01T07-51-30-946Z_01a23096-5f82-777d-b3d9-1a6f4940bb94/DiffPaneSplitCorrectness.md), collected 2026-12-01T08:09:33.356Z.

{
  "verdict": "pass",
  "checked": [
    "draggedDiff (paneSplit.ts:80-85) traced by hand: floor min(220,sum/2), grab point kept; tests (300/700, dx 79-81, 479/480/900, sum 400) fail if floor, min/max or sign is wrong",
    "diffColumns least matches the drag floor; readDiffSplit pins the 0.01/0.99 edges, Infinity and the merge shape; a swapped share fails the 30fr/70fr test; paneColumns output unchanged",
    "One binding shared by header and strip; accepts = wrapper or direct svg only; bands pointer-events:none. Sentence state: no listeners, null hosts; listener test fails on null host or host swap",
    "useStorage syncs storage across windows; each store spreads createDiffSplit once; merge key untouched (test); no compareColumns/side= left in frontend",
    "Mutation: all 4 changed .ts files run. Consts :30,31,41 are #732 static class (precedent), values asserted. Other survivors sit on unchanged lines, outside SP11",
    "Smoke covers every brief Acceptance line (compare, range, merge). No risk row owned by touched files (RK34's owner, the editor, untouched). Deviations accepted. No tests run"
  ],
  "findings": [
    {
      "file": "docs/architecture.md",
      "line": 2311,
      "severity": "nit",
      "problem": "architecture.md:2311 and project-map tree.md:281 still name the removed `compareColumns()`. The implementer's docs hand-off does not list them, so readers will look for a function that no longer exists.",
      "fix": "Add both lines to the docs keeper's list so they name `diffColumns(diffSplit)` and the divider."
    }
  ]
}
