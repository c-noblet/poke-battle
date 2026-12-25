#!/usr/bin/env bash
# Checks, builds and releases the binary that the publish workflow runs.
# usage: scripts/release.sh [--no-publish]
set -euo pipefail
cd "$(dirname "$0")/.."

readonly TARGET=x86_64-unknown-linux-musl
readonly ASSET=poke-battle-$TARGET
publish=yes
case "${1:-}" in
  "") ;;
  --no-publish) publish=no ;;
  *) echo "usage: scripts/release.sh [--no-publish]" >&2; exit 2 ;;
esac

if [ -n "$(git status --porcelain)" ]; then
  echo "error: the tree is dirty, commit or stash first" >&2
  exit 1
fi
sha=$(git rev-parse HEAD)
git fetch --quiet origin
if [ -z "$(git branch --remotes --contains "$sha")" ]; then
  echo "error: push $sha before releasing it" >&2
  exit 1
fi

scripts/check.sh

rustup target list --installed | grep -qx "$TARGET" || rustup target add "$TARGET"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
cargo build --release --locked --target "$TARGET"

out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
cp "$CARGO_TARGET_DIR/$TARGET/release/poke-battle" "$out/$ASSET"
scripts/notices.sh "$TARGET" "$out/THIRD-PARTY-NOTICES.txt"
cp "$(rustc --print sysroot)/share/doc/rust/COPYRIGHT-library.html" "$out/rust-std-COPYRIGHT.html"
(cd "$out" && sha256sum "$ASSET" > "$ASSET.sha256")

tag="v$(date -u +%Y%m%d)-${sha:0:7}"
gh release create "$tag" "$out/$ASSET" "$out/$ASSET.sha256" \
  "$out/THIRD-PARTY-NOTICES.txt" "$out/rust-std-COPYRIGHT.html" LICENSE \
  --target "$sha" --title "$tag" --notes "Built from $sha." --latest

if [ "$publish" = yes ]; then
  gh workflow run publish.yml --ref main
fi
