# Request — `yamt --diff=!<iid> --unreviewed` prints a merge request's files not yet reviewed

Settled with the owner on 2026-12-02 (session 62); details by the orchestrator as owner (OR13), the owner may veto.
Follows plan §2 #204 (the ⋮ menu's "Copy unreviewed paths") for the terminal; marks per #195/#196.

## Owner's words

- (after the ⋮ menu) "also add a flag for it: yamt --diff=!gitlabmrid --unreviewed"

## Rules

1. **Command.** `yamt --diff=!<iid> --unreviewed [--repo <path>]`: `<iid>` is a merge request number of the GitLab
   project of the repository at `--repo` (default the current folder), found as the merge-request page finds it
   (the project's remote). No window opens.
2. **Same list as the menu.** It prints the path of every file of the merge request's changes, as its changes window
   would list them now (GitLab's current `base_sha..head_sha`, commits fetched as opening the window does), whose
   Reviewed mark is not "reviewed": unmarked and changed-since-review both, the one rule of #201/#204. One path per
   line on stdout, each line ending in `\n` (terminal convention; nothing printed when none is left), in the list's
   order (the window's list view; the tree view is a window setting the terminal does not have). The path is the one
   the row shows (a rename's new path).
3. **Marks.** The marks are the ones the window for that merge request keeps (`--review-of=<project>!<iid>`), read,
   never written. A window open on the same merge request does not stop the command.
4. **Failures.** No GitLab project, unknown merge request, GitLab unreachable, a broken marks file: a one-line reason
   on stderr, exit code not 0, nothing on stdout.
5. **Flags.** `--unreviewed` needs `--diff=!<iid>`; with any other mode or with `--mr`/`--ai`/`--review-of`/`--mr-*`
   it is refused by name. `--help` documents both.

## Owner's answers

1. `yamt --diff=!<iid>` without `--unreviewed` opens that merge request's changes window, as clicking it on the
   merge-request page does (same lookup, same fetch, same `--review-of` marks and heading; a window already showing it
   answers as the page does). `--ai` and `--mr` keep their meaning there. (Owner: "yes".)
2. Bash and zsh rewrite an unquoted `!12` (history expansion), so `--diff=!12` needs quotes. yamt also accepts
   `--mr=<iid>`, which needs none, as the same thing: `yamt --mr=12` ≡ `yamt '--diff=!12'`, and
   `yamt --mr=12 --unreviewed` ≡ `yamt '--diff=!12' --unreviewed`. A bare `--mr` keeps its meaning (start on the
   merge-request page). (Owner chose "also `--mr=12`".)

Shown to the owner, no objection: a merged or closed merge request is refused with a reason, as the page refuses it;
`yamt --diff=!12` keeps the terminal until the window closes, as `yamt --diff=a..b` does.

## Acceptance

On the GitLab playground (or the fake GitLab the merge-request tests use): mark two files of a merge request Reviewed
in its changes window, close it; `yamt --diff=!<iid> --unreviewed` prints the other files, list order, exit 0; push a
change to a reviewed file → it is printed again; all reviewed → prints nothing, exit 0; a wrong iid → stderr reason,
exit ≠ 0. `yamt --diff=!<iid>` opens the same window the merge-request page opens for it. `just check` passes.

## Non-goals

Writing marks from the terminal; JSON output; tree order; a project other than the repository's own.
