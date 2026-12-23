default:
    @just --list

build:
    cargo build --workspace --release

test:
    cargo test --workspace --release --locked
    cargo clippy --workspace --release --all-targets --locked -- -D warnings

install:
    ./install.sh

[doc("Release a version: just release --alpha | --beta | --stable [VERSION] [--dry-run]")]
release *args:
    @pkg/release.sh {{ args }}
