pub use database::PorterDatabase;

mod database;
pub(crate) mod helpers;
pub(crate) mod runtime;
#[cfg(debug_assertions)]
pub mod sdk;

use std::{
    fmt::Debug,
    path::{Path, PathBuf},
};

use serde_json::Value as JsonValue;

use crate::{
    input::Inputs,
    porter::runtime::{JsCtxExt as _, load_porter_module, with_runtime},
    prelude::*,
};

#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Porter {
    pub(crate) manifest: Manifest,
    pub(crate) script: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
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

#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct InstallManifest {
    pub(crate) inputs: Inputs,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Config(Vec<Section>);

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Section {
    label_key: Option<String>,
    config: Vec<Field>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Field {
    name: String,
    label_key: Option<String>,
    r#type: FieldType,
    default: Option<JsonValue>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum FieldType {
    String,
    Number,
    Bool,
    Select(SelectField),

    Subdirectory(SubdirectoryField),
    ExecutableType,
    Scope,
    Path,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SelectField {
    r#type: SelectType,
    options: Vec<String>,
    expended_by_default: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum SelectType {
    Single,
    Multiple,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SubdirectoryField {
    extensions: Vec<String>,
    expended_by_default: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ConfigValue(pub JsonValue);

impl Porter {
    #[tracing::instrument(err)]
    pub async fn from_identifier(identifier: &str) -> Result<Self> {
        let porter_path = Self::resolve_porters_dir()?.join(format!("{identifier}.ts"));
        Self::from_path(&porter_path).await
    }

    #[tracing::instrument(err)]
    pub async fn from_path(path: &Path) -> Result<Self> {
        let source = tokio::fs::read_to_string(path).await?;
        let script = utils::compile::to_js(&source)?;
        let manifest = Self::get_manifest(&script).await?;

        Ok(Self {
            manifest,
            script: script.clone(),
        })
    }

    #[tracing::instrument(err)]
    pub(crate) fn resolve_porters_dir() -> Result<PathBuf> {
        let exe_parent = std::env::current_exe()?
            .parent()
            .map(Path::to_path_buf)
            .ok_code(CoreError::ExecutableDirectoryUnavailable)?;

        let mut candidates = vec![exe_parent.join("porters")];

        if let Ok(cwd) = std::env::current_dir() {
            candidates.push(cwd.join("porters"));
        }

        candidates.push(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("..")
                .join("..")
                .join("porters"),
        );

        for path in &candidates {
            if path.exists() {
                return Ok(path.clone());
            }
        }

        Ok(candidates.remove(0))
    }

    #[tracing::instrument(skip(script), err)]
    pub async fn get_manifest(script: &str) -> Result<Manifest> {
        let script = script.to_owned();

        let manifest = with_runtime(|ctx| {
            Box::pin(async move {
                let ns = load_porter_module(ctx.clone(), script).await?;
                let manifest_value = ctx.e(ns.get("default"))?;
                let manifest: Manifest = rquickjs_serde::from_value(manifest_value)?;
                Ok::<Manifest, CoreError>(manifest)
            })
        })
        .await?;

        Ok(manifest)
    }
}
