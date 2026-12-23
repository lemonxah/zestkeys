#!/bin/bash
set -euo pipefail

cd "$(dirname "$0")"
BIN="$HOME/.local/bin"
SHARE="${XDG_DATA_HOME:-$HOME/.local/share}"
mkdir -p "$BIN" "$SHARE/applications" "$SHARE/icons" "$HOME/.clap" "$HOME/.vst3"

cp -r --remove-destination bin/. "$BIN/"
cp -r --remove-destination clap/. "$HOME/.clap/"
cp -r --remove-destination vst3/. "$HOME/.vst3/"
cp -r --remove-destination share/icons/. "$SHARE/icons/"
for entry in share/applications/*.desktop; do
    sed "s|^Exec=\(.*\)|Exec=\"$BIN/\1\"|" "$entry" > "$SHARE/applications/${entry##*/}"
done

echo "Programs are in $BIN, plugins in ~/.clap and ~/.vst3"
