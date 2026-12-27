#!/usr/bin/env bash
# Make the pictures of the last run of the test `every_state_looks_as_approved` the approved
# ones. Only when the owner has seen them and said yes.
#   scripts/approve.sh               every component
#   scripts/approve.sh table field   these components
set -euo pipefail

cd "$(dirname "$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")")"

new=target/approval
approved=crates/components/tests/approved
mkdir -p "$approved"
shopt -s nullglob

[ $# -gt 0 ] || set -- '*'
for component in "$@"; do
  pattern="c-${component//_/-}-state-*.png"
  # shellcheck disable=SC2206 # the pattern is meant to expand
  pictures=($new/$pattern)
  if [ ${#pictures[@]} -eq 0 ]; then
    echo "approve.sh: no pictures of '$component' in $new; run the test first" >&2
    exit 1
  fi
  # shellcheck disable=SC2086 # the pattern is meant to expand
  rm -f $approved/$pattern
  for picture in "${pictures[@]}"; do
    case $picture in
      *-diff.png) ;;
      *) cp "$picture" "$approved/" ;;
    esac
  done
done
