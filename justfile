set default-list

setup:
    cargo install cargo-binstall
    cargo binstall cargo-edit
    cargo binstall cargo-deny
    cargo binstall cargo-sort-derives
    cargo binstall just
    cargo binstall just-lsp

check *args:
    cargo clippy --locked {{ args }}

fmt:
    just fmt-rust-derives
    cargo +nightly fmt

fmt-derives:
    cargo sort-derives --order "Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize, Type"

update:
    rustup toolchain update
    cargo upgrade --incompatible
    just check-rust

build-windows-path-shim:
    cargo +nightly build --manifest-path tools/windows_path_shim/Cargo.toml --release
