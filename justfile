default:
    just --list

setup:
    cargo install cargo-sort-derives
    cargo install just
    cargo install tauri-cli
    pnpm install

dev:
    cargo tauri dev

build:
    cargo tauri build

check:
    just cargo-check
    just pnpm-check

cargo-check:
    cargo clippy

pnpm-check:
    pnpm --filter appporter check
    pnpm --filter appporter knip
    pnpm lint

fmt:
    cargo +nightly fmt
    pnpm fmt

update:
    rustup toolchain update
    cargo update
    pnpm self-update
    pnpm update

gen-porter-sdk:
    cargo run -p appporter-porter-sdk

build-windows-path-shim:
    cargo +nightly build --manifest-path tools/windows-path-shim/Cargo.toml --release
