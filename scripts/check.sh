#!/usr/bin/env bash
# The quality gate, run by the pre-push hook and by release.sh.
set -euo pipefail
cd "$(dirname "$0")/.."

# Without the sprites some tests skip silently.
if [ ! -d assets/trainers-front ]; then
  echo "error: assets/ is missing, see the README" >&2
  exit 1
fi

cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo deny check
