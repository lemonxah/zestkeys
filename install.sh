#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
names=(Piano Organ Guitar Bass Strings Winds Drums Pad Scat Synth C64)
packages=()
for name in "${names[@]}"; do
  packages+=(-p "zestkeys-${name,,}")
done
cargo xtask bundle "${packages[@]}" --release
cargo build --release --bins "${packages[@]}"
cargo build --release -p zestkeys
apps="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
mkdir -p "$HOME/.clap" "$HOME/.vst3" "$HOME/.local/bin" "$apps"
for name in "${names[@]}"; do
  id="zestkeys-${name,,}"
  install -m 755 "target/bundled/ZestKeys $name.clap" "$HOME/.clap/ZestKeys $name.clap.new"
  mv "$HOME/.clap/ZestKeys $name.clap.new" "$HOME/.clap/ZestKeys $name.clap"
  cp -r --remove-destination "target/bundled/ZestKeys $name.vst3" "$HOME/.vst3/"
  install -m 755 "target/release/$id-standalone" "$HOME/.local/bin/$id.new"
  mv "$HOME/.local/bin/$id.new" "$HOME/.local/bin/$id"
  printf '[Desktop Entry]\nType=Application\nName=ZestKeys %s\nExec=%s\nIcon=audio-midi\nCategories=AudioVideo;Audio;Music;\nTerminal=false\n' \
    "$name" "$HOME/.local/bin/$id" > "$apps/$id.desktop"
done
install -m 755 target/release/zestkeys "$HOME/.local/bin/zestkeys.new"
mv "$HOME/.local/bin/zestkeys.new" "$HOME/.local/bin/zestkeys"
printf '[Desktop Entry]\nType=Application\nName=ZestKeys\nComment=Every ZestKeys instrument in one window\nExec=%s\nIcon=audio-midi\nCategories=AudioVideo;Audio;Music;\nTerminal=false\n' \
  "$HOME/.local/bin/zestkeys" > "$apps/zestkeys.desktop"
echo "Installed ZestKeys and ${#names[@]} instruments"
