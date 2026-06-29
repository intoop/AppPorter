#![allow(clippy::unwrap_used)]

pub fn export(types_path: &str, helpers_path: &str) {
    let mut types = specta::TypeCollection::default();

    types
        .register::<crate::transaction::tasks::TaskList>()
        .register::<crate::porter::Config>()
        .register::<crate::input::Inputs>()
        .register::<crate::input::InputValue>()
        .register::<crate::instance::NewInstance>()
        .register::<crate::operation::Operation>()
        .register::<crate::preferences::Preferences>()
        .register::<serde_json::Value>();

    #[cfg(windows)]
    types.register::<appporter_utils::windows::file_metadata::ExeDetails>();

    specta_typescript::Typescript::default()
        .bigint(specta_typescript::BigIntExportBehavior::BigInt)
        .export_to(types_path, &types)
        .unwrap();

    let functions = crate::porter::helpers::porter_helpers_specta(&mut types);
    appporter_utils::export::export_functions_to_dts(&functions, helpers_path);

    appporter_utils::export::fmt(types_path);
    appporter_utils::export::fmt(helpers_path);
}
