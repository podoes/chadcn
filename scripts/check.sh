#!/usr/bin/env bash
# The gate: `check` (devenv) runs this. `check fast` is the quick tier (fmt + cargo check);
# plain `check` is the full gate, run once before handing work back.
set -euo pipefail

cd "$(dirname "$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")")"

mode=full
case "${1:-}" in
  "") ;;
  fast) mode=fast ;;
  *)
    echo "usage: check [fast]" >&2
    exit 2
    ;;
esac

# Parallel agents queue here instead of running several full gates at once (RAM thrash).
if [ -z "${VJ_GATE_LOCKED:-}" ]; then
  mkdir -p "${XDG_CACHE_HOME:-$HOME/.cache}"
  VJ_GATE_LOCKED=1 exec flock "${XDG_CACHE_HOME:-$HOME/.cache}/vj-gate.lock" "$0" "$@"
fi

if [ "$mode" = fast ]; then
  cargo fmt --all --check
  cargo check --workspace --all-targets --locked
  exit 0
fi

# Several agents run gates at once on one machine: take half the cores unless the caller chose.
if [ -z "${CARGO_BUILD_JOBS:-}" ]; then
  jobs=$(($(nproc) / 2))
  export CARGO_BUILD_JOBS=$((jobs > 0 ? jobs : 1))
fi

# A build may rewrite checked in files (crates/components/build.rs writes the module
# lists); what was committed must be what it writes.
tree() {
  git status --porcelain
  git diff HEAD | git hash-object --stdin
}
before=$(tree)

cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
if [ "$(tree)" != "$before" ]; then
  git status --short >&2
  echo "check: the build changed the tree; commit what it wrote and run again" >&2
  exit 1
fi
cargo nextest run --workspace --all-features --locked --no-tests=pass
cargo test --workspace --doc --all-features --locked
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features --locked
cargo deny check
shellcheck scripts/*.sh
typos
