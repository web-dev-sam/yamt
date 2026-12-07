# CorrectnessReviewMrConflictCountsWeb

Agent output (`agent://CorrectnessReviewMrConflictCountsWeb`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-07T11-28-34-760Z_01a25043-41c8-70d7-9791-3f127c29f649/CorrectnessReviewMrConflictCountsWeb.md), collected 2026-12-07T13:15:37.642Z.

{
  "verdict": "pass",
  "checked": [
    "readiness.ts output matches the brief: files = paths+morePaths; 'git names no conflicting file' only at 0; 'and n more' and not-text line only above 0; singulars via size.ts counted; all nine reason texts are word for word.",
    "Local ConflictCount/NotCountedReason/LineCounts types match bindings.ts:322,944,1246; a new Rust reason fails typecheck. The fixture draft's `{ ...cycle, also }` keeps its count (the !620 assertion pins it).",
    "By hand: mutants of the changed lines (+→−, files===0, >0→>=0 for morePaths/notText, the '; ' join, also.length, count.kind) each fail a readiness.test.ts case; size.ts is reported at 100%.",
    "Acceptance tests: readiness.test.ts covers every listed case, plus the nine-reason test.each and the icon; the data test pins !640, !639, !636 and !620; the fixture test pins !638's counted row at 1,000 ms.",
    "Accepted deviations: 'nine lines' is a miscount in the brief (10 in all, as observed); types not exported; docs lines for the keeper; ui/AGENTS.md repliesOf matches mergeRequests.ts:175; open risks accepted.",
    "The only consumer is MergeRequestReadiness.vue (tooltip + aria-label take readinessText as is). No risk-register row covers these files. I ran no tests."
  ],
  "findings": [
    {
      "file": ".omp/run/mutants/MrConflictCountsWeb.survivors.txt",
      "line": 2,
      "severity": "should",
      "rule_id": "VF7",
      "problem": "The three kept groups are labelled (a) 'equivalent', but the implementer's own hand mutations each failed a test. That makes them (b) gate-covered #732 artefacts, as MrConflictsGitlabR1 says. The other ~190 of the 199 survivors are not said to be on unchanged lines. Nothing gets harder as the app grows, but the wrong label trains later runs to keep real gaps.",
      "fix": "Relabel each group as 'gate-covered (#732): killed under web-test by <test name>' and add a line saying the other survivors are on unchanged lines."
    }
  ]
}
