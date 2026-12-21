# Final run — copy source branch name

Request `docs/slices/request-mr-copy-branch.md`; commits `3881d4cc`, `1b492b69`, `3946533b`, `a8b61755` and the docs
keeper's commit. Read-only; fix nothing.

## Steps

A. `just check` (map-check included).

B. WebKit fixture (`just app-session start-fixture --name cbf --diff --mr list --open-mr --size 1280x800`), dark and
light: the copy icon sits after the `!iid · created … · +n −n · n files` line and before the labels, columns
unchanged; hover words `Copy source branch name: <branch>`; a click writes exactly the row's branch (wrap
`navigator.clipboard.writeText` to read it), opens no page (`mergeRequests.fixture_page` not logged), shows the check
and `Copied <branch>` for about 2 s, then the copy icon again; the fork row copies a bare name; a rejected
`writeText` shows the error-coloured icon and `Copy failed` for about 2 s.

C. Real app on the fake GitLab (`just app-session start-app --name cbr --diff --dir <repo> --glab merge-requests
   --mr`): !12's button copies `feature`, !13's `snooze`, the fork !8's `deploy-previews` (read the clipboard on the
private display, or the wrapped `writeText`); the opener log gains no page from these clicks.

Report each step with verbatim evidence.
