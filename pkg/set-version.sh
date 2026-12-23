#!/bin/bash
set -euo pipefail

VERSION="${1:?usage: pkg/set-version.sh VERSION}"
[[ "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.]+)?$ ]] || { echo "not a version: $VERSION" >&2; exit 1; }
cd "$(dirname "$0")/.."
sed -i "0,/^version = \".*\"/s//version = \"$VERSION\"/" Cargo.toml
cargo update --workspace
sed -i "s/^_tag=.*/_tag=v$VERSION/" pkg/arch/zestkeys/PKGBUILD
sed -i "s/^pkgver=.*/pkgver=${VERSION/-/}/" pkg/arch/zestkeys/PKGBUILD
sed -i "s/^pkgrel=.*/pkgrel=1/" pkg/arch/zestkeys/PKGBUILD
sed -i "s/^Version:.*/Version:        ${VERSION/-/\~}/" pkg/rpm/zestkeys.spec
echo "Version is now $VERSION"
