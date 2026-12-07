# CorrectnessReviewMrConflictCountsCore

Agent output (`agent://CorrectnessReviewMrConflictCountsCore`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-07T11-28-34-760Z_01a25043-41c8-70d7-9791-3f127c29f649/CorrectnessReviewMrConflictCountsCore.md), collected 2026-12-07T12:12:46.071Z.

{
  "verdict": "pass",
  "checked": [
    "count.rs:20-33 matches design §2.1 per kind (LocalOnly/BothSame local.len, RemoteOnly remote.len, base.len deleted, Conflict local+remote); exhaustive match, no wildcard; inner and outer sums saturate.",
    "count.rs unit tests would fail if the feature were deleted or a side swapped: lens 2/3/5 are distinct per kind; the saturation test overflows added, deleted, the inner local+remote and the outer sum separately.",
    "tests/counts.rs: split_inclusive matches compute_chunks's \\n-only line space (arch §3.1). The delta property catches a wrong side or a doubled BothSame; the swap property catches a count read by pane.",
    "Open risk accepted: prop_assume plus both_apart. If DEFAULT_GAP grows, the test aborts loudly; it does not pass silently.",
    "text.rs keeps session's check order. Tests pin the 7999/8000 probe, MAX_TEXT_BYTES vs +1, the order across sides, and the side order. decode.rs maps all 3 reasons exhaustively and tests them; session's is_binary imports still resolve.",
    "Mutants: 12, 8 caught, 4 unviable, 0 missed, so no kept survivor for VF7 to grade. Deviations accepted: expect(dead_code), docs-keeper lines for tree.md, arch §3.1/§3.3 and RK6 (its detector still names decode.rs tests)."
  ],
  "findings": []
}
