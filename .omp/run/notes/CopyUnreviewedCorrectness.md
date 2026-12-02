# CopyUnreviewedCorrectness

Agent output (`agent://CopyUnreviewedCorrectness`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-02T21-01-30-430Z_01a2388f-fdbe-7633-94b9-2bd42c5fae5e/CopyUnreviewedCorrectness.md), collected 2026-12-02T21:14:02.005Z.

{
  "verdict": "pass",
  "checked": [
    "Rules 1-2: unreviewedPaths = sidebarOrder filtered by isLeftToReview, the predicate leftToReview and reviewedFolders share. RangeApp.vue:78 passes FileList's mode. reviewedFolders rewrite behaves the same.",
    "rangeFolderSums tests: list [b.ts, a/x.ts] vs tree [a/x.ts, b.ts] fails if mode is ignored; changedSinceReview expected; empty case covered. Mutation run: 62 killed, 0 kept.",
    "Rules 3-4: aria-disabled item stays focusable; success closes, focus back on the opener. Failure sets 'Copy failed', logs and keeps the menu open; watch(openFor) resets the label. WebKit smoke saw this.",
    "RangeFilesMenu.test.ts (SSR): [] renders aria-disabled=true with the 'Every file is reviewed' title; two paths render enabled, no title, one menuitem. Inverting the disabled rule fails the test.",
    "Deviations accepted: no Teleport (shot shows no clipping); aria-disabled for keyboard focus; log field is a count; shared isLeftToReview. Real-app range-repo.sh check is outside the brief; left to the verifier.",
    "FileList.vue: an empty optional menu slot renders nothing, so the merge and compare headers are unchanged. No test file run; no block depended on one."
  ],
  "findings": [
    {
      "file": "frontend/src/ui/RangeFilesMenu.vue",
      "line": 33,
      "severity": "should",
      "problem": "No automated test covers copyUnreviewed's decisions: the disabled guard, close on success, the 'Copy failed' label with log.warn, and the reset on close. Only the one-time WebKit smoke does (Stryker skips .vue files, and the SSR test cannot click). As the app grows, a change to useDropdownMenu's close or openFor could break them while just check stays green.",
      "fix": "Move the decision into a pure .ts helper (e.g. copyResult(paths, write) → nothing|copied|failed) and unit-test its three outcomes; or accept this as the repo's pattern, as in ServerMenu.vue."
    }
  ]
}
