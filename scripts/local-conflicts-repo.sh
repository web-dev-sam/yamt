#!/usr/bin/env bash
# Usage: scripts/local-conflicts-repo.sh <dir>
# Builds the smoke repository of the merge-request list's local conflict check (plan §2 #149) and its conflict counts
# (plan §2 #208): the repository of scripts/mr-conflict-repo.sh, whose fake GitLab (the bare `.git/fake-gitlab.git`)
# also holds `refs/merge-requests/<iid>/head` for !40–!48 of tests/glab/local-conflicts (none for !49; !44's points at
# feature/due-dates while GitLab names feature/clean, a push in flight), !45's head: a commit from a fork, based on
# main's tip and adding src/board/colours.ts, pushed only to that ref, so no branch and not the checkout holds it, and
# !40's branches `release/many` and `feature/many`, both from main's first commit, which conflict in nine files:
# card.ts's `return` line (feature/many also changes the `title` line), the seven src/many/f<n>.ts each adds, and
# assets/logo.bin, binary on both. All made in a throwaway clone and pushed only to the fake GitLab. Names and dates
# are fixed, so the commit ids never change: tests/glab/local-conflicts uses them. Prints the command that opens the
# merge-request page. Uses no user or system git config (risk RK19).
set -euo pipefail
# shellcheck source=scripts/git-sandbox.sh
source "$(dirname "$0")/git-sandbox.sh"

[ $# -eq 1 ] || die "usage: $0 <dir>"

"$(dirname "$0")/mr-conflict-repo.sh" "$1" >/dev/null
isolate_git_config

bare="$(cd "$1" && pwd)/.git/fake-gitlab.git"
bare_git() {
    git --git-dir="$bare" "$@"
}

# $1: iid, $2: the branch its head ref points at.
head_ref() {
    bare_git update-ref "refs/merge-requests/$1/head" "refs/heads/$2"
}

head_ref 41 feature/clean
head_ref 42 feature/due-dates
head_ref 43 feature/merged
head_ref 44 feature/due-dates
head_ref 46 feature/clean
head_ref 47 feature/due-dates
head_ref 48 feature/clean

dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
git clone -q "$bare" "$dir"
write src/board/colours.ts 'export const COLOURS = ["red", "green", "blue"] as const;\n'
commit_at 2026-10-08T10:00:00+02:00 "Card colours"
repo_git push -q origin HEAD:refs/merge-requests/45/head

# $1: the branch, from main's first commit; $2: what card.ts's label returns; $3: its `title` line; $4: the word in
# each src/many/f<n>.ts and in assets/logo.bin; $5: the date.
many_branch() {
    local n
    repo_git checkout -q -b "$1" "$first"
    write src/board/card.ts "export interface Card {\n  id: string;\n  $3\n}\n\nexport function label(card: Card): string {\n  return $2;\n}\n"
    for n in 1 2 3 4 5 6 7; do
        write "src/many/f$n.ts" "export const F$n = \"$4\";\n"
    done
    write assets/logo.bin "PNG\\0$4\\n"
    commit_at "$5" "Many files: $4"
    repo_git push -q origin "$1"
}

first=$(repo_git rev-list --max-parents=0 HEAD)
many_branch release/many 'card.title.trim()' 'title: string;' release 2026-10-09T10:00:00+02:00
many_branch feature/many 'card.title.toUpperCase()' 'title: string; // shown on the card' feature 2026-10-10T10:00:00+02:00
head_ref 40 feature/many

root=$(cd "$1" && pwd)
echo "local-conflicts-repo: $root is on develop; GitLab holds the head refs of !40–!48, !45's only there."
echo "Open its merge-request page with:"
echo "cd $root && yamt --diff"
