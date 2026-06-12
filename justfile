default:
    just --list

setup:
    cargo install cargo-binstall
    cargo binstall cargo-edit
    cargo binstall cargo-deny
    cargo binstall cargo-sort-derives
    cargo binstall just
    cargo binstall just-lsp
    cargo binstall tauri-cli
    pnpm install --frozen-lockfile --ignore-scripts

dev-tauri:
    cargo tauri dev

build-tauri:
    cargo tauri build

check:
    just check-rust
    just check-web

check-rust:
    cargo deny check
    cargo clippy --all-targets --all-features --locked

check-web:
    pnpm install --frozen-lockfile --ignore-scripts
    pnpm --filter appporter build
    pnpm --filter appporter check
    pnpm --filter appporter knip
    pnpm lint

fmt:
    just fmt-rust
    just fmt-web

fmt-rust:
    just fmt-rust-derives
    cargo +nightly fmt

fmt-rust-derives:
    cargo sort-derives --order "Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize, Type"

fmt-web:
    pnpm fmt

update:
    just update-rust
    just update-web

update-rust:
    rustup toolchain update
    cargo upgrade --incompatible
    cargo deny check

update-web:
    pnpm self-update
    pnpm update --recursive --latest
    pnpm audit --audit-level high

gen-porter-sdk:
    cargo run -p appporter-porter-sdk

build-windows-path-shim:
    cargo +nightly build --manifest-path tools/windows-path-shim/Cargo.toml --release
