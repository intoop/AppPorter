pub use database::PorterDatabase;
pub use inner::{Config, ConfigResult, ConfigState, Metadata, Porter};
pub(crate) use runtime::{JsCtxExt, JsRuntime, load_porter_module};

mod database;
mod helpers;
mod runtime;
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
        porter::runtime::{JsCtxExt as _, JsRuntime, load_porter_module},
        prelude::*,
    };

    #[derive(Debug, Default, Serialize, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct Porter {
        pub(crate) identifier: String,
        pub(crate) metadata: Metadata,
        pub(crate) entries: Entries,

        pub(crate) script: String,
    }

    #[derive(Debug, Default, Serialize, Deserialize, Type)]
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

    #[derive(Debug, Serialize, Deserialize, Type)]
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

            Ok(Self {
                identifier: Self::get_identifier(&script).await?,
                metadata: Self::get_metadata(&script).await?,
                entries: Self::get_entries(&script).await?,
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

        pub async fn get_identifier(script: &str) -> Result<String> {
            let runtime = JsRuntime::new().await?;

            runtime
                .with(|js_ctx| {
                    let porter_module = load_porter_module(&js_ctx, script, false)?;
                    porter_module
                        .get::<_, String>("identifier")
                        .context("Porter must export `identifier`")
                })
                .await
        }

        pub async fn get_metadata(script: &str) -> Result<Metadata> {
            let runtime = JsRuntime::new().await?;

            runtime
                .with(|js_ctx| {
                    let porter_module = load_porter_module(&js_ctx, script, false)?;
                    js_ctx.globals().set("__porterModule", porter_module)?;
                    let metadata_json = js_ctx.e(js_ctx
                        .eval::<String, _>("JSON.stringify(globalThis.__porterModule.metadata)"))?;
                    serde_json::from_str(&metadata_json).context("Porter must export `metadata`")
                })
                .await
        }

        pub async fn get_entries(script: &str) -> Result<Entries> {
            let runtime = JsRuntime::new().await?;

            runtime
                .with(|js_ctx| {
                    let porter_module = load_porter_module(&js_ctx, script, false)?;
                    js_ctx.globals().set("__porterModule", porter_module)?;
                    let entries_json = js_ctx.e(js_ctx.eval::<String, _>(
                        "JSON.stringify(globalThis.__porterModule.entries ?? null)",
                    ))?;
                    let entries = serde_json::from_str::<Option<Entries>>(&entries_json)
                        .context("Failed to parse porter entries")?;
                    let entries = entries.unwrap_or_default();
                    Ok(entries)
                })
                .await
        }
    }
}
