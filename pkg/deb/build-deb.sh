#!/bin/bash
set -euo pipefail

cd "$(dirname "$0")/../.."
[ "${ZESTKEYS_INNER:-}" = 1 ] || exec pkg/container.sh deb "${1:-debian:12}" pkg/deb/build-deb.sh

VERSION=$(grep '^version' Cargo.toml | head -1 | sed 's/.*"\(.*\)".*/\1/; s/-/~/')
ARCH=$(dpkg --print-architecture)
FULL="$VERSION-$SUFFIX"
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
TREE="$WORK/zestkeys"
OUT="$PWD/target/packages"

cargo build --workspace --release --locked
mkdir -p "$TREE/DEBIAN" "$WORK/debian" "$OUT"
pkg/stage.sh "$TREE/usr" "$CARGO_TARGET_DIR/release"
install -Dm644 LICENSE "$TREE/usr/share/doc/zestkeys/copyright"

printf 'Source: zestkeys\n\nPackage: zestkeys\nArchitecture: any\n' > "$WORK/debian/control"
mapfile -t BINARIES < <(find "$TREE/usr/bin" "$TREE/usr/lib" -type f)
LIBRARIES=$(cd "$WORK" && dpkg-shlibdeps -O "${BINARIES[@]}" | sed -n 's/^shlibs:Depends=//p')
WINDOW="libx11-6, libx11-xcb1, libxcb1, libxcursor1, libxkbcommon0, libxkbcommon-x11-0, libegl1, libgl1, libvulkan1, mesa-vulkan-drivers | libgl1-mesa-dri"

cat > "$TREE/DEBIAN/control" <<EOF
Package: zestkeys
Version: $FULL
Section: sound
Priority: optional
Architecture: $ARCH
Depends: $LIBRARIES, $WINDOW
Recommends: pipewire-jack | libjack-jackd2-0, xdg-desktop-portal
Installed-Size: $(du -sk "$TREE" | cut -f1)
Maintainer: lemonxah <lemonxah@users.noreply.github.com>
Homepage: https://github.com/lemonxah/zestkeys
Description: Physically modelled instruments
 Piano, organ, guitar, bass, strings, winds, drums, pad, scat singer, synthesizer and SID chip as
 CLAP and VST3 plugins and as standalone programs. Every sound is computed
 while you play. No samples are used.
EOF

dpkg-deb --build --root-owner-group "$TREE" "$OUT/zestkeys_${FULL}_$ARCH.deb"
