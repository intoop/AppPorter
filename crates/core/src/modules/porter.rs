pub use database::PorterDatabase;

mod database;

use std::fmt::Debug;

use crate::{ext::Ext, input::Inputs, prelude::*};

#[derive(Debug, Clone, Default, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Porter {
    pub(crate) manifest: Manifest,
    pub(crate) script: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Manifest {
    pub(crate) identifier: String,
    pub(crate) name: String,
    pub(crate) icon: Option<String>,
    pub(crate) version: String,
    pub(crate) author: String,
    pub(crate) description: String,
    pub(crate) install: InstallManifest,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct InstallManifest {
    pub(crate) inputs: Inputs,
}

impl Ext for Porter {
    type Manifest = Manifest;

    fn get_ext_type() -> &'static str {
        "porter"
    }

    fn from(manifest: Self::Manifest, script: String) -> Self {
        Self { manifest, script }
    }

    fn sdk_defination() -> &'static str {
        r"
export function definePorter(porter) {
    return porter;
}
export function defineInstall() {
    return (definition) => definition;
}
export function derived() {
    return { derived: true };
}
"
    }

    #[cfg(debug_assertions)]
    #[allow(clippy::unwrap_used)]
    fn export_sdk(path: &Path) {
        let path = path.join("porters").join("types");
        let types_path = path.join("types.d.ts");
        let helpers_path = path.join("helpers.d.ts");

        let mut types = specta::TypeCollection::default();

        types
            .register::<crate::transaction::tasks::TaskList>()
            .register::<crate::ext::config::Config>()
            .register::<Inputs>()
            .register::<crate::input::InputValue>()
            .register::<crate::instance::NewInstance>()
            .register::<crate::operation::Operation>()
            .register::<crate::preferences::Preferences>()
            .register::<serde_json::Value>();

        #[cfg(windows)]
        types.register::<appporter_utils::windows::file_metadata::ExeDetails>();

        specta_typescript::Typescript::default()
            .bigint(specta_typescript::BigIntExportBehavior::BigInt)
            .export_to(&types_path, &types)
            .unwrap();

        let functions = crate::ext::helpers_specta(&mut types);
        appporter_utils::export::export_functions_to_dts(&functions, "porter-types", &helpers_path);

        appporter_utils::export::fmt(&types_path);
        appporter_utils::export::fmt(&helpers_path);
    }
}
