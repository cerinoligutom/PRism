#!/usr/bin/env bash
# Says whether a pull request changes anything that the Rust checks in ci.yml
# read. When it only changes the website or the window, they have nothing to find
# and would keep it waiting. Writes `affected=true` or `affected=false`.
#
# Needs a checkout with `fetch-depth: 2`: GitHub checks the pull request merged
# into main, so what it changes is the difference to that commit's first parent.
#
# On main everything is checked every time, so a gap in here would show up there.
set -euo pipefail

if [ "${GITHUB_EVENT_NAME:-}" != pull_request ]; then
  echo "affected=true" >> "$GITHUB_OUTPUT"
  exit
fi

# With -z git writes every path as it is. Otherwise it puts quotes around some.
changed="$(git diff -z --name-only --no-renames HEAD^1 HEAD | tr '\0' '\n')"
# Some tests compare the window's files with Rust's own lists. Rust's code names
# those files with a path that leads out of its folder.
named="$(git grep -hoE '(\.\./)+[[:alnum:]_./-]+' -- src-tauri | sed -E 's#^(\.\./)+##' | sort -u)"

if grep -E '^(src-tauri/|\.cargo/|rust-toolchain|\.github/workflows/ci\.yml$|scripts/[^/]+\.sh$)' <<< "$changed" ||
  grep -xF "$named" <<< "$changed"; then
  echo "Rust reads the files above, so everything runs."
  echo "affected=true" >> "$GITHUB_OUTPUT"
else
  echo "::notice::Nothing that Rust reads has changed, so there was nothing to check here."
  echo "affected=false" >> "$GITHUB_OUTPUT"
fi
