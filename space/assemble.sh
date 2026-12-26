#!/usr/bin/env bash
# Copy what the server needs into DEST, along with a mind that has already
# been taught: its words and weights, never what they were learned from.
#   space/assemble.sh DEST [TAUGHT.words]     # from the root of this repository
set -euo pipefail
dest="$1"
taught="${2:+$(realpath "$2")}"
cd "${CLANKER_SOURCE:-$(dirname "$0")/..}"
rm -rf "$dest/rust" "$dest/engine"
mkdir -p "$dest/rust" "$dest/engine"
cp -P space/Dockerfile space/README.md "$dest/"
cp -P Cargo.toml Cargo.lock "$dest/rust/"
cp -rP crates "$dest/rust/crates"
cp -P clanker/engine/*.py "$dest/engine/"
# A server that already has a mind needs none.
[ -n "$taught" ] || exit 0
install -m 644 "$taught" "$dest/taught.words"
# What it was taught from, one source to a line, shown on the About page.
install -m 644 "${taught%.words}.from" "$dest/taught.from"
