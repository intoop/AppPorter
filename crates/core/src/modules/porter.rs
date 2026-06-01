pub use database::PorterDatabase;
pub use inner::{Config, ConfigResult, ConfigState, Metadata, Porter};

mod database;
pub(crate) mod helpers;
pub(crate) mod runtime;
pub mod sdk;

mod inner {
    use std::{
        fmt::Debug,
        path::{Path, PathBuf},
    };

    use serde_json::Value as JsonValue;
    use utils::compile::to_js;

    use crate::{
        entry::Entries,
        porter::runtime::{JsCtxExt as _, load_porter_module, with_runtime},
        prelude::*,
    };

    #[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct Porter {
        pub(crate) identifier: String,
        pub(crate) metadata: Metadata,
        pub(crate) entries: Entries,

        pub(crate) script: String,
    }

    #[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct Metadata {
        pub(crate) name: String,
        pub(crate) icon: Option<String>,
        pub(crate) version: String,
        pub(crate) author: String,
        pub(crate) description: String,
    }

    #[derive(Debug, Serialize, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct ConfigState {
        pub(crate) state: JsonValue,
        pub(crate) config: Config,
    }

    #[derive(Debug, Default, Serialize, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct Config(Vec<Section>);

    #[derive(Debug, Serialize, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub(crate) struct Section {
        name: Option<String>,
        config: Vec<Input>,
    }

    #[derive(Debug, Serialize, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub(crate) struct Input {
        name: String,
        label: String,
        r#type: InputType,
        default: Option<JsonValue>,
    }

    #[derive(Debug, Serialize, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub(crate) enum InputType {
        String,
        Number,
        Bool,
        Select(SelectType, Vec<String>),

        ExecutableType,
        Scope,
        Path,
    }

    #[derive(Debug, Clone, Copy, Serialize, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub(crate) enum SelectType {
        Single,
        Multiple,
    }

    #[derive(Debug, Clone, Serialize, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct ConfigResult {
        pub(crate) state: JsonValue,
        pub(crate) config: JsonValue,
    }

    impl Porter {
        pub async fn from_identifier(identifier: &str) -> Result<Self> {
            let porter_path = Self::resolve_porters_dir()?.join(format!("{identifier}.ts"));
            Self::from_path(&porter_path).await
        }

        pub async fn from_path(path: &Path) -> Result<Self> {
            let source = tokio::fs::read_to_string(path)
                .await
                .with_context(|| format!("Failed to read porter script: {}", path.display()))?;
            let script = to_js(&source).with_context(|| {
                format!("Failed to compile porter script to JS: {}", path.display())
            })?;
            let (identifier, metadata, entries) = Self::get_manifest(&script).await?;

            Ok(Self {
                identifier,
                metadata,
                entries,
                script: script.clone(),
            })
        }

        pub(crate) fn resolve_porters_dir() -> Result<PathBuf> {
            let exe_parent = std::env::current_exe()
                .context("Failed to get current executable path")?
                .parent()
                .map(Path::to_path_buf)
                .ok_or_else(|| anyhow!("Failed to get parent directory of current executable"))?;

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

        pub async fn get_manifest(script: &str) -> Result<(String, Metadata, Entries)> {
            let script = script.to_owned();

            let manifest = with_runtime(|ctx| {
                Box::pin(async move {
                    let ns = load_porter_module(ctx.clone(), script).await?;
                    let identifier: String = ctx.e(ns.get("identifier"))?;
                    let metadata_value = ctx.e(ns.get("metadata"))?;
                    let metadata: Metadata = rquickjs_serde::from_value(metadata_value)?;
                    let entries_value = ctx.e(ns.get("entries"))?;
                    let entries: Entries = rquickjs_serde::from_value(entries_value)?;

                    Ok::<(String, Metadata, Entries), anyhow::Error>((
                        identifier, metadata, entries,
                    ))
                })
            })
            .await?;

            Ok(manifest)
        }
    }
}
