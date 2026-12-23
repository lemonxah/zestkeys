#!/bin/bash
set -euo pipefail

usage() {
    echo "usage: just release --alpha | --beta | --stable [VERSION] [--dry-run]" >&2
    exit 1
}

fail() {
    echo "$1" >&2
    exit 1
}

CHANNEL=
BASE=
DRY=
for arg in "$@"; do
    case "$arg" in
        --alpha | --beta | --stable) [ -z "$CHANNEL" ] || usage; CHANNEL="${arg#--}" ;;
        --dry-run) DRY=1 ;;
        *) [[ "$arg" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ && -z "$BASE" ]] || usage; BASE="$arg" ;;
    esac
done
[ -n "$CHANNEL" ] || usage

cd "$(dirname "$0")/.."
git fetch --quiet --tags origin

tagged() {
    git rev-parse --quiet --verify "refs/tags/v$1" >/dev/null
}

if [ -z "$BASE" ]; then
    BASE=$(grep '^version' Cargo.toml | head -1 | sed 's/.*"\(.*\)".*/\1/; s/-.*//')
    while tagged "$BASE"; do
        BASE="${BASE%.*}.$((${BASE##*.} + 1))"
    done
fi
tagged "$BASE" && fail "$BASE is already released"

if [ "$CHANNEL" = stable ]; then
    VERSION="$BASE"
else
    if [ "$CHANNEL" = alpha ] && [ -n "$(git tag --list "v$BASE-beta*")" ]; then
        fail "$BASE already has a beta, so an alpha would count as older. Use --beta, or give a new version."
    fi
    VERSION="$BASE-$CHANNEL"
    COUNT=2
    while tagged "$VERSION"; do
        VERSION="$BASE-$CHANNEL.$COUNT"
        COUNT=$((COUNT + 1))
    done
fi
TAG="v$VERSION"

echo "Next release: $TAG"
[ -z "$DRY" ] || exit 0

[ "$(git branch --show-current)" = main ] || fail "switch to main first"
[ -z "$(git status --porcelain)" ] || fail "commit or stash your changes first"
git merge-base --is-ancestor origin/main HEAD || fail "GitHub has newer commits, run git pull --rebase first"

pkg/set-version.sh "$VERSION"
undo() {
    git checkout --quiet -- Cargo.toml Cargo.lock pkg/arch/zestkeys/PKGBUILD pkg/rpm/zestkeys.spec
    echo "Nothing was released." >&2
}
trap undo ERR
cargo test --workspace --release --locked --quiet
cargo clippy --workspace --release --all-targets --locked --quiet -- -D warnings
trap - ERR

if ! git diff --quiet; then
    git commit --quiet --all --message "Release $VERSION"
fi
git tag --annotate "$TAG" --message "ZestKeys $VERSION"
git push --atomic origin main "$TAG"
echo "$TAG is pushed. GitHub is building the packages: https://github.com/lemonxah/zestkeys/actions"
