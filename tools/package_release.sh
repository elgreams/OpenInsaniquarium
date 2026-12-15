#!/bin/bash
# Local release dry run (docs/RELEASING.md step 4): build the release binary
# and package it the way .github/workflows/release.yml's Linux "Package" step
# does, into target/package/openinsaniquarium-<version>-linux-x86_64.tar.gz,
# then run tools/check_release.sh on it. Usage: bash tools/package_release.sh
set -euo pipefail
cd "$(dirname "$0")/.."

# No `dev` feature (Bevy dynamic_linking) in release builds.
cargo build --release --locked --bin openinsaniquarium

VERSION=$(cargo metadata --no-deps --format-version 1 | python3 -c "import json,sys; print(next(p['version'] for p in json.load(sys.stdin)['packages'] if p['name']=='insaniquarium-app'))")
NAME=linux-x86_64
DIR=openinsaniquarium-$VERSION-$NAME
OUT=target/package
mkdir -p "$OUT"

# Remove only this version's previous archive and folder. The folder is
# emptied file by file and rmdir'd, so anything unexpected in it stops the
# script instead of being deleted.
rm -f "$OUT/$DIR.tar.gz"
if [ -d "$OUT/$DIR" ]; then
  rm -f "$OUT/$DIR"/{LICENSE-MIT,LICENSE-APACHE,README.md,CHANGELOG.md,data-path.txt,openinsaniquarium}
  rm -f "$OUT/$DIR/gameData/PUT-GAME-FILES-HERE.txt"
  [ ! -d "$OUT/$DIR/gameData" ] || rmdir "$OUT/$DIR/gameData"
  rmdir "$OUT/$DIR"
fi

# Same contents as the workflow's Linux branch.
mkdir "$OUT/$DIR"
cp LICENSE-MIT LICENSE-APACHE README.md CHANGELOG.md "$OUT/$DIR"/
cp -r dist/data-path.txt dist/gameData "$OUT/$DIR"/
cp target/release/openinsaniquarium "$OUT/$DIR"/
(cd "$OUT" && tar -czf "$DIR.tar.gz" "$DIR")

bash tools/check_release.sh "$OUT/$DIR.tar.gz"
ls -l "$OUT/$DIR.tar.gz"
