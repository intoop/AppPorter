pub use database::Database;

mod database;

use crate::{input::Inputs, plugin::Plugin, prelude::*};
use std::fmt::Debug;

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

impl Plugin for Porter {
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
        let api_path = path.join("api.d.ts");

        let mut types = specta::TypeCollection::default();

        types
            .register::<crate::operation::task::TaskList>()
            .register::<crate::plugin::config::Config>()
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

        let functions = crate::plugin::api_specta(&mut types);
        appporter_utils::export::export_functions_to_dts(&functions, "porter-types", &api_path);

        appporter_utils::export::fmt(&types_path);
        appporter_utils::export::fmt(&api_path);
    }
}
