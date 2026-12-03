# Verify unreviewed-flag — final pass

Request `docs/slices/request-unreviewed-flag.md` (rules 1–5, owner's answer 1, acceptance); design
`docs/slices/briefs/unreviewed-flag-design.md` option A; proposed plan §2 #205, #206. Feature commits of
`unreviewed-flag-marks`, `unreviewed-flag-lookup`, `unreviewed-flag-cli`, then the docs commit. Read-only recipes; no
mutation run.

## A. Gate

`just check` (map-check, bindings-check and arch-check included).

## B. Setup (fake GitLab, private display)

```sh
rr=$(mktemp -d)/rr; scripts/range-repo.sh "$rr"
home=$(mktemp -d)
fake="PATH=$PWD/scripts/fake-glab:$PATH YAMT_FAKE_GLAB=$PWD/tests/glab/merge-requests HOME=$home"
```

`app-session start-app --home "$home"` gives the app `HOME=$home` without `XDG_DATA_HOME`
(`frontend/scripts/app-session/start.ts:106-118`), so the window and the terminal share
`$home/.local/share/yamt/reviewed/`.

## C. The window from the terminal (owner's answer 1)

1. `just app-session start-app --name uv --range '!12' --repo "$rr" --glab merge-requests --home "$home"`
   (passes `--diff=!12`). The window's line reads `!12 Reminders before a card is due` and `feature → main`; the list
   is !12's files. Shot.
2. Mark the first two files of the list Reviewed (the Reviewed button on each). `stop`.
3. With `--mr` (`start-app … --mr`): the window opens on its merge-request page. `stop`.
4. With the window of step 1 open again, `env $fake target/debug/yamt '--diff=!12'` from a terminal → `yamt: !12 is
   already open in another yamt window.`, exit 2. Keep that window open for D.2.

## D. `--unreviewed`

1. `env $fake target/debug/yamt '--diff=!12' --unreviewed --repo "$rr"; echo "exit $?"` → every path of !12's list
   but the two marked, one per line, in the window's list-view order (compare with the ⋮ "Copy unreviewed paths" in list
   view: same lines, the terminal's each ending in a newline), `exit 0`, nothing else on stderr.
2. Same command while the window of C.4 is open → the same output (rule 3). `stop` the window.
3. The marks folder's files (`find "$home/.local/share/yamt/reviewed" -type f -exec sha256sum {} +`) are identical
   before and after D.1 (read, never written).
4. "Push a change to a reviewed file": with a fresh `home`, mark every file of `--range 5f9d381..feature~1
   --review-of 'taskboard/taskboard!12'` Reviewed in the window (`start-app … --range 5f9d381..feature~1 --review-of
   'taskboard/taskboard!12'`), `stop`; then D.1's command → exactly the 9 paths of the cli test
   `a_file_changed_since_its_mark_is_listed_again` (the files `feature`'s last commit changed after their mark, plus
   `data/big.txt` and `public/logo.png`, which the marked range does not hold), `exit 0`. (`531ea52..feature~1` is the
   wrong range: the last commit changes none of its files, finding #2623.)
5. All reviewed: in `--range '!12'`'s window mark every file, `stop`; D.1's command prints nothing, `exit 0`.
6. `'--diff=!99'` → stdout empty, one line `yamt: !99 is not an open merge request of this repository's GitLab
   project.`, exit 2; `'--diff=!15'` (merged) the same kind of line; a folder without a GitLab remote (`mktemp -d` with
   `git init`) → one `yamt:` line naming it, exit 2.
7. Flags: `--unreviewed` alone, with `--mr`, with `--ai`, with `--review-of=x!1`; `'--diff=!0'`; `--mr=x`;
   `--mr=12 '--diff=!12'`; each refused by name, exit 2; `yamt --help` shows both `'--diff=!<iid>'` lines, the
   `--mr=<iid>` line and `--unreviewed`.
8. `env $fake target/debug/yamt '--diff=!12' --unreviewed --repo "$rr" | head -1; echo "${PIPESTATUS[0]}"` → one
   path, `0`, no panic text.
9. Owner's answer 2: `env $fake target/debug/yamt --mr=12 --unreviewed --repo "$rr"`, typed unquoted in bash, gives
   D.1's output (that `--mr=12` alone opens the same window as `'--diff=!12'` is pinned by the args tests).

## Evidence

Each command with its stdout, stderr and exit status; the shot of C.1; the checksums of D.3; the ⋮ copy of D.1;
`just check`'s summary line.
