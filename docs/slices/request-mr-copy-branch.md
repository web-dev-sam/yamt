# Request — merge-request list: copy a row's source branch name

Owner, 2026-12-21 (session 66). Details by the orchestrator as owner (OR13), the owner may veto. Proposed plan §2
#211.

## Owner's words

- "in the mr list there should be a button to copy the origin source branch name of the MR"

## Rules

1. Every row of the merge-request list has a copy button for its source branch name: GitLab's `sourceBranch`, the
   bare branch name exactly as GitLab sends it (no remote prefix, no `refs/heads/`). A fork's row copies the same
   bare name (the branch in the fork's project); no fork prefix.
2. Place: the row's second line, right after the `!12 · created … · +n −n · n files` text and before the labels. An
   icon button (copy icon), so the row's columns and the header stay aligned as they are.
3. Hover words name what is copied: `Copy source branch name: <branch>`; the button's accessible name says the same.
4. A click copies the name to the clipboard and never opens the merge request's page (it is a row control, like the
   description button). Success: the icon becomes a check for 2 seconds (the success toast's time), hover words
   `Copied <branch>`. Failure: the icon shows the error colour for 2 seconds, hover words `Copy failed` (the app's
   existing word).
5. The name comes with the list's own GitLab answer (one more field in the list query); no extra call per click.
6. Unchanged: every other row control, the row's click, the columns, the filters and search, every other window.

## Acceptance

- A row's button copies exactly its `sourceBranch`; a fork row copies the bare name.
- Clicking the button does not open the GitLab page; the row's other controls are unchanged.
- Real app on the fake GitLab: the button on a row copies that row's branch from the fake answer.

## Non-goals

- Copying the target branch, a `git checkout` command, or the fork's project path.
- Showing the branch name as text on the row.
