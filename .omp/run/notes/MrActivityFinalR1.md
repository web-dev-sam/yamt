# MrActivityFinalR1

Agent output (`agent://MrActivityFinalR1`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-31T21-12-25-171Z_01a2cdf2-6753-73bc-b30e-c504e70edacf/MrActivityFinalR1.md), collected 2027-01-01T00:33:56.678Z.

{
  "gate": "fail",
  "failures": [
    {
      "step": "web-unused (knip --include exports,types)",
      "excerpt": "pnpm -C frontend \"$@\"\n$ knip --include exports,types\nUnused exported types (2)\nActivityWhat    type  src/ipc/index.ts:75:46\nActivityStatus  type  src/ui/mergeRequestActivity.ts:37:13\n[ELIFECYCLE] Command failed with exit code 1.\nerror: recipe `frontend` failed on line 184 with exit code 1\n\nEarlier steps all passed: fmt-check, clippy, test (nextest Summary [17.796s] 1734 tests run: 1734 passed, 68 skipped), deny (advisories ok, bans ok, licenses ok, sources ok — the field-offset fix from 84203ab5 holds), bindings-check (no diff), fixtures-check (no diff), web-lint, web-typecheck, web-test (Test Files 326 passed (326), Tests 5040 passed (5040)). The gate stopped at web-unused, so arch-check, map-check, golden, sfc-order and hooks-test did not run and there is no hooks or map-check output to report."
    }
  ],
  "smoke": [],
  "environment": "main at 499243d6, clean tree. rustc 1.99.0 (b940084d7 2026-09-28), node v26.15.1, pnpm 12.0.0. just check took about 117s; full log in /tmp/vf-check.log. No smoke steps were run, as the brief asked."
}
