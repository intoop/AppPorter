set default-list
toolchain := env("RUST_FMT_TOOLCHAIN", "+nightly")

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
    just check-tauri
    just check-porters

check-rust:
    cargo deny check
    cargo clippy --all-targets --all-features --locked

check-tauri:
    pnpm install --frozen-lockfile --ignore-scripts
    pnpm audit --audit-level high
    pnpm --filter appporter check
    pnpm --filter appporter knip
    pnpm lint

check-ext:
    pnpm tsc --noEmit -p extensions/porters/tsconfig.json
    pnpm tsc --noEmit -p extensions/sources/tsconfig.json
    pnpm eslint extensions

fmt:
    just fmt-rust
    just fmt-prettier

fmt-rust:
    just fmt-rust-derives
    cargo {{ toolchain }} fmt

fmt-rust-derives:
    cargo sort-derives --order "Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize, Type"

fmt-prettier:
    pnpm fmt

update:
    just update-cargo
    just update-pnpm

update-cargo:
    rustup toolchain update
    cargo upgrade --incompatible
    just check-rust

update-pnpm:
    pnpm self-update
    pnpm update --recursive --latest
    just check-tauri

gen-ext-sdk:
    cargo run -p appporter-ext-sdk

build-windows-path-shim:
    cargo +nightly build --manifest-path tools/windows-path-shim/Cargo.toml --release
