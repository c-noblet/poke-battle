#!/usr/bin/env bash
# Writes the licence texts of everything linked into or compiled into the release binary.
# usage: scripts/notices.sh TARGET OUT_FILE
set -euo pipefail
cd "$(dirname "$0")/.."

readonly target=$1 out=$2
# The vendored musl notice has to match the libc.a that Rust links.
readonly MUSL_VERSION=1.2.5

libc="$(rustc --print sysroot)/lib/rustlib/$target/lib/self-contained/libc.a"
if ! grep -qaF "$MUSL_VERSION" "$libc"; then
  echo "error: Rust no longer links musl $MUSL_VERSION, refresh licenses/musl-COPYRIGHT" >&2
  exit 1
fi

section() {
  [ -s "$2" ] || { echo "error: missing licence text $2" >&2; exit 1; }
  printf '\n%s\n%s\n%s\n\n' "$(printf '=%.0s' {1..78})" "$1" "$(printf '=%.0s' {1..78})"
  cat "$2"
}

tree=$(cargo tree --locked -e normal --target "$target" --prefix none --format '{p}')
crates=$(sed 's/ (\*)$//; s/ (proc-macro)//' <<<"$tree" | awk '{print $1, substr($2, 2)}' | sort -u)
metadata=$(cargo metadata --locked --format-version 1)

{
  echo "Third-party notices for the poke-battle binary ($target)."
  echo "The Rust standard library notices are in the rust-std-COPYRIGHT.html asset."
  section "poke-battle" LICENSE
  section "musl $MUSL_VERSION (C library, statically linked)" licenses/musl-COPYRIGHT
  section "PokeAPI data (compiled in from data/pokemon.json)" licenses/pokeapi-BSD-3-Clause

  while read -r name version; do
    [ "$name" = poke-battle ] && continue
    info=$(jq -er --arg n "$name" --arg v "$version" \
      '.packages[] | select(.name == $n and .version == $v) | "\(.manifest_path)\t\(.license)"' <<<"$metadata")
    dir=$(dirname "${info%$'\t'*}")
    files=$(find "$dir" -maxdepth 1 -type f \
      \( -iname 'licen[cs]e*' -o -iname 'copying*' -o -iname 'copyright*' -o -iname 'notice*' -o -iname 'unlicense*' \) |
      LC_ALL=C sort)
    [ -n "$files" ] || { echo "error: no licence file in $name $version" >&2; exit 1; }
    while read -r file; do
      section "$name $version (${info#*$'\t'}): ${file##*/}" "$file"
    done <<<"$files"
  done <<<"$crates"
} > "$out"
