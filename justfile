default:
    @just --list

build:
    cargo build --workspace --release

test:
    cargo test --workspace --release --locked
    cargo clippy --workspace --release --all-targets --locked -- -D warnings

install:
    ./install.sh

[doc("Release a version: just release [--alpha | --beta] [VERSION] [--dry-run]")]
release *args:
    @pkg/release.sh {{ args }}

[doc("Upload the released version to the Ubuntu PPA: just ppa [--rev N] [--no-upload] [--dry-run]")]
ppa *args:
    @pkg/deb/release-ppa.sh {{ args }}

[doc("Push the released version to the AUR, which just release already does for stable versions: just aur [--build] [--no-push]")]
aur *args:
    @pkg/arch/release-aur.sh {{ args }}
