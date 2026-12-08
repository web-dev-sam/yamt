# Docs keeper — review mode, Dock/menu start, AI switch (request `docs/slices/request-mr-review-launch.md`)

Base `243c897c`; feature commits since: `6abc57b6` + `7a10835f` (parts A, B, E), `887265ad` (settings), `a64c7478` +
`a6cbf261` (shell), `6c8d318c` (web). Part C: no code change (note `.omp/run/notes/MrPersonPickWeb.md`). Notes
`.omp/run/notes/MrReviewListWeb*.md`, `MrLaunch*.md`. Design `docs/slices/briefs/mr-launch-design.md` §3 (plan #210 text,
RK81–RK83, §3.3 the docs list) is the source for part D.

## Owned

`docs/architecture.md`, `docs/plan.md` (§2 rows #165 amended, #209, #210; #41, #43, #108, #144 amended),
`.omp/skills/project-map/**`, `.omp/skills/ipc-contract/SKILL.md`, `.omp/skills/risk-register/SKILL.md` (RK81–RK83),
`.omp/skills/rust-conventions/SKILL.md` (the one-`unsafe` line only), `CHANGELOG.md` (Unreleased), `.readmer/readme.json`
and `README.md` (regenerate with `readmer`; `readmer check` exit 0).

## What changed (write it in each doc's own words)

- **Parts A, B, E (plan #209, amends #165):** a review-mode pick sets only `filters.review` (core `withReview`;
  `reviewing` gone); `MergeRequestReviewSort.vue` deleted, the review-mode button's tooltip/aria-label is the order's words
  (`REVIEW_MODE` off, `reviewSortedText` sorted, `reviewFailedText` + error colour failed), its `active` prop gone; the
  Discussions button sits in the page header right of the title.
- **Part D (plan #210):** design §3. Also: the single `unsafe` moved from `graphics.rs` to
  `src-tauri/src/start_environment.rs` `set_before_any_thread`, called only by `graphics.rs` and `login_path.rs`
  (arch-check enforces both; amends #43); macOS launcher start asks the login shell for `PATH` (owner's answer 3,
  `login_path.rs`, 5 s, falls back to the `Info.plist` `PATH`); second windows drop `YAMT_LAUNCHER`; the crate-private
  enum in `crates/merge-requests/src/project.rs` is `ProjectRefusal`, the shell's IPC type is `NoProject`; new files
  `ui/AiSetting.vue`, `ui/noProjectText.ts`, `src-tauri/src/{last_project,login_path,start_environment}.rs`,
  `src-tauri/{yamt.desktop,Info.plist}`, `crates/settings/src/last_project.rs`.
- Owner's answers 1–2 (2026-12-08): a click while yamt is open only brings it forward; no menu entry for a plain
  AppImage.
- README: `--ai` and `YAMT_AI` gone; the AI is Settings → "AI agent" (off by default, kept, applies to windows opened
  afterwards); starting from the app menu / Dock opens the last project's merge-request page; `--last-project`.
- CHANGELOG Unreleased: Added / Changed / Removed in the file's style.

## Acceptance

`just map-check` ok; `readmer check` exit 0; no remaining `reviewing(`, `MergeRequestReviewSort`, `--ai`, `YAMT_AI`
(outside history rows that say they were removed) in the owned docs. Report each file's change in one line.
