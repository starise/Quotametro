#!/usr/bin/env bash
# Checks every non-merge commit message in BASE..HEAD with the commit-msg hook.
set -euo pipefail

base="${1:?Missing base}"
head="${2:?Missing head}"

# Cocogitto 7.0.0 needs a Git signature even when verifying stdin.
git config --local user.name 'Repo Setup CI'
git config --local user.email 'repo-setup-ci@example.invalid'
# The commit-msg hook holds the message rules, so CI applies the same ones.
mise exec cocogitto -- cog install-hook commit-msg
hook="$(git rev-parse --git-path hooks)/commit-msg"

message="$(mktemp)"
trap 'rm -f "$message"' EXIT
# Assigned first so that a bad range fails the check instead of looping over nothing.
commits="$(git rev-list --no-merges "$base..$head")"
for commit in $commits; do
  git show -s --no-show-signature --encoding=UTF-8 --format=%B "$commit" -- > "$message"
  # Cocogitto drops `#` lines and can ignore merge and autosquash messages.
  subject="$(awk '{ sub(/^[[:space:]]+/, "") } /^[^#]/ { print; exit }' "$message")"
  case "$subject" in
    'Merge '* | 'Pull request'* | 'fixup!'* | 'squash!'* | 'amend!'*)
      echo "Commit $commit has a merge or autosquash message." >&2
      echo 'Fold fixups with git rebase --autosquash, or reword, then force push.' >&2
      exit 1 ;;
  esac
  "$hook" "$message" || { echo "Reword commit $commit." >&2; exit 1; }
done
