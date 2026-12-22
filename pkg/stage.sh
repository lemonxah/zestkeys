#!/bin/bash
set -euo pipefail

USAGE="usage: pkg/stage.sh DESTINATION [RELEASE_DIR]"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEST="${1:?$USAGE}"
BUILD="${2:-$ROOT/target/release}"
MACHINE="$(uname -m)"

entry() {
    mkdir -p "$DEST/share/applications"
    printf '[Desktop Entry]\nType=Application\nName=%s\nComment=%s\nExec=%s\nIcon=zestkeys\nCategories=AudioVideo;Audio;Music;Midi;\nTerminal=false\n' \
        "$2" "$3" "$1" > "$DEST/share/applications/$1.desktop"
}

if [ "${WITH_LAUNCHER:-}" = 1 ]; then
    install -Dm755 "$BUILD/zestkeys" "$DEST/bin/zestkeys"
    entry zestkeys "ZestKeys" "Modelled instruments: open any of them from one window"
fi

for pair in \
    "Piano:Physically modelled concert grand piano" \
    "Organ:Pipe organ with three manuals and pedal" \
    "Guitar:Steel, nylon and electric guitar" \
    "Bass:Electric bass guitar, fretted and fretless" \
    "Strings:Bowed and plucked strings, solo or section" \
    "Drums:Modelled drum kit" \
    "Pad:Layered evolving pads" \
    "Scat:Scat singer that follows how hard you play" \
    "Synth:Virtual analogue polyphonic synthesizer" \
    "C64:SID sound chip instrument"; do
    name="${pair%%:*}"
    id="zestkeys-${name,,}"
    library="$BUILD/lib${id//-/_}.so"
    install -Dm755 "$BUILD/$id-standalone" "$DEST/bin/$id"
    install -Dm755 "$library" "$DEST/lib/clap/ZestKeys $name.clap"
    bundle="$DEST/lib/vst3/ZestKeys $name.vst3/Contents/$MACHINE-linux"
    mkdir -p "$bundle"
    ln -f "$DEST/lib/clap/ZestKeys $name.clap" "$bundle/ZestKeys $name.so"
    entry "$id" "ZestKeys $name" "${pair#*:}"
done

install -Dm644 "$ROOT/images/zestkeys.svg" "$DEST/share/icons/hicolor/scalable/apps/zestkeys.svg"
install -Dm644 "$ROOT/images/zestkeys.png" "$DEST/share/icons/hicolor/256x256/apps/zestkeys.png"
