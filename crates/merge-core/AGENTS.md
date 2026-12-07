Owner skill: `skill://rust-conventions`. Pure diff3 chunk model: no I/O, no git, no serde_json, no tauri (clippy `disallowed_*`, `just arch-check`). Public API documented with `///` one-liners (`missing_docs`); tests: unit in-file, invariants via proptest, goldens via insta in `crates/cli`.

`compare(left, right)` is the 2-way diff behind `yamt --diff` (plan §2 #95): `compute_chunks(left, left, right)` with `COMPARE_GAP` 0 for the lines, `side_word_changes` in both directions for the word marks, line spaces `LeftLine`/`RightLine`; no second diff rule.

`decode_texts` (`text.rs`) is the one rule for whether three sides are shown as text (risk RK6): the merge window's, through session, and the conflict count's. `line_counts` (`count.rs`) is the count of the merge-request list's conflict hover: a file's chunks counted as the merge window shows them.
