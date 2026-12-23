#!/bin/bash
set -euo pipefail

STAGED="$(cd "${1:?usage: pkg/tarball/build-tarball.sh STAGED_DIR [VERSION]}" && pwd)"
cd "$(dirname "$0")/../.."
VERSION="${2:-$(grep '^version' Cargo.toml | head -1 | sed 's/.*"\(.*\)".*/\1/')}"
NAME="zestkeys-$VERSION-linux-$(uname -m)"
OUT="$PWD/target/packages"
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
TREE="$WORK/$NAME"

mkdir -p "$TREE/share" "$OUT"
cp -a "$STAGED/bin" "$TREE/bin"
cp -a "$STAGED/lib/clap" "$TREE/clap"
cp -a "$STAGED/lib/vst3" "$TREE/vst3"
cp -a "$STAGED/share/applications" "$STAGED/share/icons" "$TREE/share/"
for plugin in "$TREE"/clap/*.clap; do
    name=$(basename "$plugin" .clap)
    ln -f "$plugin" "$TREE/vst3/$name.vst3/Contents/$(uname -m)-linux/$name.so"
done
install -m755 pkg/tarball/install.sh "$TREE/install.sh"
install -m644 LICENSE "$TREE/LICENSE"

tar -C "$WORK" --sort=name --owner=0 --group=0 --numeric-owner -cf - "$NAME" | xz -T0 -6 > "$OUT/$NAME.tar.xz"
echo "$OUT/$NAME.tar.xz"
