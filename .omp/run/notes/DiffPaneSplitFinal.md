# DiffPaneSplitFinal

Agent output (`agent://DiffPaneSplitFinal`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-01T07-51-30-946Z_01a23096-5f82-777d-b3d9-1a6f4940bb94/DiffPaneSplitFinal.md), collected 2026-12-01T08:18:36.397Z.

{
  "gate": "pass",
  "failures": [
    {
      "step": "B1/B3 brief recipe: drag --dx ±600 / ±1200 (and merge --dx -600/+350/+300/-500)",
      "excerpt": "The brief says these drags end inside the viewport. At 1280x800 they don't: the pointer ends past x=1280 or x=0. app-session: webdriver POST /session/<id>/actions: move target out of bounds: / error: recipe `app-session` failed on line 89 with exit code 1. In both cases the column still stopped at 220 px. After a failed drag, the next actions in the same WebDriver session went to the wrong place. Merge dark: double-clicking 'Local and Result widths' moved the Result/Remote divider (stored {local:0.2348,remote:0.5304}), not thirds. The drags right after it changed nothing. [INFERENCE] the mouse button stays pressed after an action fails, so this is in the app-session/WebDriver harness, not the feature. Fix: in-viewport --dx values in the brief (e.g. +460/-1000 compare, -300/+250 merge). In a clean in-viewport sequence every step passed (see smoke)."
    }
  ],
  "smoke": [
    {
      "recipe": "A just check",
      "observed": "EXIT 0 in 52.9s. nextest: 'Summary [ 14.764s] 1588 tests run: 1588 passed, 65 skipped'. vitest: 'Test Files 316 passed (316)'. hooks-test: 'tests 18 pass 18 fail 0'.",
      "pass": true
    },
    {
      "recipe": "B1 compare start-fixture --diff-case words 1280x800, dark",
      "observed": "Separator 40px at x742.5, 3 dots. Start 488.5/40/488.5. Divider +150 → 638.5/40/338.5, separator x892.5, {\"left\":0.6535}. Strip -100 → 538.5/40/438.48. +600 (out-of-bounds error) → 757/40/220. -1200 (error) → 220/40/757. Double-click → 488.5/40/488.5, {\"left\":0.5}. +120, then reload → 608.5/40/368.48 kept. Shots /tmp/vf/c-dark-0.png, c-dark-minleft.png, c-dark-reload.png",
      "pass": true
    },
    {
      "recipe": "B1 compare, light (data-theme=light)",
      "observed": "Double-click: 488.5/40/488.5. +150: 638.5/40/338.5. Strip -100: 538.5/40/438.48. +460 (ends x1273): 756.98/40/220. -1000 (ends x31): 220/40/757. Double-click: 488.5/40/488.5, {\"left\":0.5}. All in-bounds, no errors. Shots /tmp/vf/c-light-minleft.png, c-light-equal.png",
      "pass": true
    },
    {
      "recipe": "B2 range start-fixture --range-case review --threads seeded, src/board/board.ts with a thread open (dark and light)",
      "observed": "Equal: editors x254 w488.5 | x782.5 w488.5, thread box x300.4 w442.6. +150: editors w638.5 | x932.5 w338.5, box w592.6. Strip -100: w538.5 | 438.5, box w492.6. +460: w757 | 220, box w710.6. -1000: w220 | 757, box w173.6. The box stays at the left column's edge, always 45.9px narrower. Light gave the same numbers. Shots /tmp/vf/r-dark-minleft.png, r-light-minleft.png",
      "pass": true
    },
    {
      "recipe": "B2 other file and sentence file",
      "observed": "Split set to {\"left\":0.6024} (588.5/40/388.5) on board.ts. tools/deploy.sh then showed the same columns and divider (shot /tmp/vf/r-deploy.png). config and docs/legacy.txt show no visible separator: checkVisibility false, and app-session reports 'no visible element named \"Left and Right widths\"'. Stored value unchanged on config, so nothing is written. Shots r-config.png, r-legacy.png",
      "pass": true
    },
    {
      "recipe": "B2 split set on compare page shows on range (same origin)",
      "observed": "Same session, went to /?diff=words: double-click, then -150 → 338.5/40/638.5, {\"left\":0.3465}. Back to /?range=review&threads=seeded, tools/deploy.sh: 338.5/40/638.5, same stored value. Shots /tmp/vf/r-viacompare.png, r-fromcompare.png",
      "pass": true
    },
    {
      "recipe": "B3 merge start-fixture default, clean in-viewport sequence (dark and light)",
      "observed": "After all the diff drags, before any merge drag: yamt.panes.split = null (untouched). Each theme: double-click → editors w312.3 ×3, {local:0.3333,remote:0.3333}. Local/Result divider -300 → local w220. Result/Remote divider +250 → 220/497/220. Double-click → thirds again. Shots /tmp/vf/m3-*.png. The earlier run with out-of-bounds drags misbehaved after each error (see failures).",
      "pass": true
    },
    {
      "recipe": "C1 real app start-app --diff --dir /tmp/vf-files --home /tmp/vf-home (fresh home)",
      "observed": "Built first: cargo tauri build --debug --no-bundle, EXIT 0. Window opened with empty Left/Right; I typed text into both (did not open files from disk). 488.5/40/488.5. Divider +130 → 618.5/40/358.5, {\"left\":0.6331}, saved to localstorage under /tmp/vf-home/.local/share/dev.yamt.merge. Stopped, restarted with the same home: 618.5/40/358.5. Shots /tmp/vf/a-1.png, a-2-restart.png",
      "pass": true
    },
    {
      "recipe": "C2 real app start-app --range main...feature --repo /tmp/vf-range (scripts/range-repo.sh), same home",
      "observed": "board.ts opened at 618.5/40/358.5, the split from C1. Divider -200 → 418.5/40/558.48, {\"left\":0.4284}. Scrolling right to 200 moved left to 120, on matching rows (shot /tmp/vf/a-range-scrolled.png: 196↔200, 251↔255 side by side). Double-click → 488.5/40/488.5, {\"left\":0.5}. Shots a-range-0.png, a-range-reset.png",
      "pass": true
    }
  ],
  "environment": "rustc 1.99.0 (b940084d7 2026-09-28), node v26.14.0, pnpm 12.0.0. HEAD 35a84630, clean tree. Fixtures: app-session MiniBrowser/WebKitWebDriver on a private display. Real app: tauri-driver on Xvfb :3. Light theme: data-theme=light set on <html> at runtime. All sessions stopped."
}
