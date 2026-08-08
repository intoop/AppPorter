pub(crate) use api::{api_specta, js_api_rqjs};
pub use config::{Config, ConfigValue};
pub use impls::{porter, porter::Porter, source, source::Source};

pub(crate) mod api;
pub(crate) mod config;
pub(crate) mod runtime;
pub(crate) mod impls {
    pub mod porter;
    pub mod source;
}

use crate::{
    plugin::runtime::{JsCtxExt as _, with_runtime},
    prelude::*,
};
use rquickjs::{Ctx, Module, Object};
use std::{
    fmt::Debug,
    path::{Path, PathBuf},
};

pub(crate) trait Plugin: 'static + Sized + Send + Sync + Debug
where
    for<'de> <Self as Plugin>::Manifest: Deserialize<'de>,
{
    type Manifest: Send;

    fn get_ext_type() -> &'static str;
    fn from(manifest: Self::Manifest, script: String) -> Self;
    fn sdk_defination() -> &'static str;

    #[tracing::instrument(err)]
    async fn from_identifier(identifier: &str) -> Result<Self> {
        let path = Self::resolve_dir()?.join(format!("{identifier}.ts"));
        Self::from_path(&path).await
    }

    #[tracing::instrument(err)]
    async fn from_path(path: &Path) -> Result<Self> {
        let source = tokio::fs::read_to_string(path).await?;
        let script = appporter_utils::compile::to_js(&source)?;
        let manifest = Self::get_manifest(&script).await?;

        Ok(Self::from(manifest, script.clone()))
    }

    #[tracing::instrument(err)]
    fn resolve_dir() -> Result<PathBuf> {
        let ext_type = Self::get_ext_type();

        let exe_parent = std::env::current_exe()?
            .parent()
            .map(Path::to_path_buf)
            .ok_code(Error::ExecutableDirectoryUnavailable)?;

        let mut candidates = vec![exe_parent.join(ext_type)];

        if let Ok(cwd) = std::env::current_dir() {
            candidates.push(cwd.join(ext_type));
        }

        candidates.push(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("..")
                .join("..")
                .join(ext_type),
        );

        for path in &candidates {
            if path.exists() {
                return Ok(path.clone());
            }
        }

        Ok(candidates.remove(0))
    }

    #[tracing::instrument(skip(script), err)]
    async fn get_manifest(script: &str) -> Result<Self::Manifest> {
        let script = script.to_owned();

        let manifest = with_runtime(|ctx| {
            Box::pin(async move {
                let ns = Self::load_module(ctx.clone(), script).await?;
                let manifest_value = ctx.e(ns.get("default"))?;
                let manifest = rquickjs_serde::from_value(manifest_value)?;
                Ok(manifest)
            })
        })
        .await?;

        Ok(manifest)
    }

    #[tracing::instrument(skip(ctx), err)]
    async fn load_api(ctx: Ctx<'_>) -> Result<()> {
        let ext_type = Self::get_ext_type();

        let (_module, promise) = ctx.e(Module::evaluate_def::<js_api_rqjs, _>(
            ctx.clone(),
            format!("{ext_type}-api"),
        ))?;

        ctx.e(promise.into_future::<()>().await)?;

        Ok(())
    }

    #[tracing::instrument(skip(ctx, script), err)]
    async fn load_module(ctx: Ctx<'_>, script: impl Into<Vec<u8>>) -> Result<Object<'_>> {
        let ext_type = Self::get_ext_type();

        let sdk_module = ctx.e(Module::declare(
            ctx.clone(),
            format!("{ext_type}-sdk"),
            format!("{SDK_DEFINATION}\n{}", Self::sdk_defination()),
        ))?;
        let (_, sdk_promise) = ctx.e(sdk_module.eval())?;
        ctx.e(sdk_promise.into_future::<()>().await)?;

        let module = ctx.e(Module::declare(
            ctx.clone(),
            format!("{ext_type}.js"),
            script,
        ))?;
        let (module, promise) = ctx.e(module.eval())?;
        ctx.e(promise.into_future::<()>().await)?;

        ctx.e(module.namespace())
    }

    #[cfg(debug_assertions)]
    fn export_sdk(path: &Path);
}

pub fn export_all_sdks(path: &Path) {
    Porter::export_sdk(path);
    Source::export_sdk(path);
}

const SDK_DEFINATION: &str = r#"
export function defineConfigPage(config) {
    if (typeof globalThis.__appporterDefineConfigPage !== "function") {
        throw new Error("defineConfigPage is unavailable");
    }
    const normalizedConfig = Array.isArray(config)
        ? config
        : Object.entries(config).map(([labelKey, fields]) => ({
              labelKey,
              config: Object.entries(fields).map(([name, field]) => ({
                  name,
                  ...field,
              })),
          }));

    return globalThis.__appporterDefineConfigPage(normalizedConfig).then((value) =>
        JSON.parse(value),
    );
}
"#;
