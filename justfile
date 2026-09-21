set default-list

setup:
    cargo install cargo-binstall
    cargo binstall cargo-edit
    cargo binstall cargo-deny
    cargo binstall cargo-sort-derives
    cargo binstall just
    cargo binstall just-lsp

run:
    cargo run

check *args:
    cargo clippy --locked {{ args }}

fmt:
    just fmt-rust-derives
    cargo +nightly fmt

fmt-derives:
    cargo sort-derives --order "Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize"

update:
    rustup toolchain update
    cargo upgrade --incompatible
    cargo update
    cargo deny check

build-windows-path-shim:
    cargo +nightly build --manifest-path crates/windows_path_shim/Cargo.toml --release
