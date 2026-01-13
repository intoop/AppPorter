#![allow(clippy::unwrap_used)]

#[test]
fn export() {
    let mut types = specta::TypeCollection::default();
    types.register::<crate::transaction::Task>();

    specta_typescript::Typescript::default()
        .header("/* eslint-disable */\n// @ts-nocheck\n")
        .formatter(|file| match std::fs::canonicalize(file) {
            Ok(path) => std::process::Command::new("cmd")
                .arg("/C")
                .arg("pnpm")
                .arg("prettier")
                .arg("--write")
                .arg(path)
                .output()
                .map(|_| ())
                .map_err(std::io::Error::other),
            Err(e) => Err(e),
        })
        .bigint(specta_typescript::BigIntExportBehavior::BigInt)
        .export_to("../../porters/types/porter-sdk.d.ts", &types)
        .unwrap();
}
