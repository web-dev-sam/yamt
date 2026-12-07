# Slice mr-conflict-counts-verify — the gate, the WebKit fixture and the real app for the conflict hover's numbers

Design: `docs/slices/briefs/mr-conflict-counts-design.md` option A. Request: `docs/slices/request-mr-list-fixes.md`
part C and "Acceptance" (`just check`). Proposed plan §2 #208. Recipes: `skill://verification` (VF4–VF11); windows
only on a private display (VF8), screenshots only from the session or the private display (VF9).

## Target

**Owned:** none (read-only commands; your scratch folder only).

**Read-only:** the whole tree.

**Needs:** `MrConflictCountsCore`, `MrConflictCountsCheck` (with `Cargo.lock` and `just bindings` committed) and
`MrConflictCountsWeb` committed. **Smoke pass** (steps B–D, no `just check`) as soon as `MrConflictCountsWeb` is
committed, beside its reviewers. **Final pass** once the docs keeper has named `crates/merge-core/src/text.rs` and
`count.rs` in the project map (`just map-check`, PM6) and applied the design's "Shared edits": `just check` once,
then B–D.

**Non-goals:** the owner's playground check (below, for the orchestrator to hand on); fixing anything (VF1); `just
mutants` (VF7).

## Contract

Scenario `tests/glab/local-conflicts/` on `scripts/local-conflicts-repo.sh <dir>` (brief `mr-conflict-counts-check.md`
"Scenario"; the measured line counts are in `tests/glab/README.md`). Words (brief `mr-conflict-counts-web.md`
"Contract"): line 1 as before; "To resolve: N lines added, N removed, N conflict lines"; "N conflicting files:"; the
paths one per line; "and N more"; "N file(s) not counted: not text"; "yamt is still merging it to count its lines";
"yamt could not count its lines: <reason>". Fixture scripts `?mr=list` (!636 counted, !639 `headMoved`) and
`?mr=local` (checked rows 1,000 ms after the end).

## Change (the steps)

**A. Gate (final pass only).** `just check` → pass, or the failing recipe and its first 30 lines.

**B. WebKit fixture.** `just app-session start-fixture --name cc --diff --mr list --size 1600x1000`; open the
merge-request page; `read` the conflict icon's label of !636 (ten lines: line 1, the counts, "7 conflicting files:", five paths,
"and 2 more", "1 file not counted: not text") and !639 ("yamt could not count its lines: its branch changed since
GitLab last looked"); hover !636's icon, `shot` the tooltip in dark and in light (no clipped line, no overflow past
the window's edge); `stop --name cc`. Then `--mr local`: !640's label at once and after 1.5 s, !638's after (brief
web "Acceptance"); stop.

**C. Real app.** `scripts/local-conflicts-repo.sh <scratch>/cc`; snapshot `git -C <scratch>/cc for-each-ref`,
`status --porcelain`, `cat .git/HEAD`, `ls .git/FETCH_HEAD`; build the debug app with its pages as
`skill://verification` says; `just app-session start-app --name cc --diff --dir <scratch>/cc --glab
local-conflicts`; open the merge-request page; once the app log's local-check line is written, `read` the labels of
!40, !42, !44, !47, !49 and compare them with `tests/glab/README.md`'s table; hover !40's icon, `shot` in dark and
light. Refresh once: the same labels, and the log's second local-check line says no merge ran (`merges 0`). Stop;
the four snapshots byte-identical to before (RK52: counting reads only).

**D. Resolve agrees (real app).** The `local-conflicts` scenario has no answers for Resolve's branch lookup, so D
uses the Resolve scenario: `scripts/mr-conflict-repo.sh <scratch>/rc`, `just app-session start-app --name rc --diff
--dir <scratch>/rc --glab mr-conflicts`; open the merge-request page; once the log's local-check line is written,
`read` the conflict icon's label of !21 (`feature/due-dates`, the scenario's resolvable conflict, `tests/glab/README.md`);
press Resolve on !21: in the merge window that opens, the sidebar lists exactly the hover's paths, and each file's
toolbar counts (`ui/summaryLabel.ts`) agree with the hover's conflict lines (paste both verbatim). Abort the merge
from the merge window; `git -C <scratch>/rc status --porcelain` empty afterwards.

**E. Parts A and B (WebKit fixture, final pass only).** Request `docs/slices/request-mr-list-fixes.md` parts A, B
"Acceptance": `just app-session start-fixture --name ab --diff --mr list --open-mr --size 1280x800`; set the Ready
filter and type a search text → Clear filters empties both (summary back to all rows); search text alone → the
button shows and empties it. Resolve !624 (the fixture's refusal) → a bottom-right toast naming `!624`, error colour,
nothing under the row; × closes it; Resolve !624 twice → one toast; Show Diff on three more rows plus a success
(Resolve !640) → four toasts, the oldest dropped; the success toast gone after 8 s. Shots dark and light. Toasts lie
over the bottom-right row controls (request rule 2): before each click, check `document.elementFromPoint` at the
target's centre is the target; if a toast covers it, scroll the row clear first, and report any click a toast took.

## Acceptance

Each step: pass/fail with the observed labels, log lines, toolbar text and snapshot comparison pasted verbatim;
screenshots' paths.

Owner check (hand on, not run): on the GitLab playground (`scripts/gitlab-playground.sh`), make a merge request whose
branch and target change the same lines of two files and one more line apart; without opening it, hover its conflict
icon in yamt's list: the numbers and paths match what Resolve's merge window then shows.
