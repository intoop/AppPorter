use std::{future::Future, pin::Pin};

use rquickjs::{AsyncContext, AsyncRuntime, Ctx, Module, Object};

use crate::prelude::*;

const PORTER_SDK: &str = r#"
export function definePorter(porter) {
    return porter;
}

export function defineInstall() {
    return (definition) => definition;
}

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

export function derived() {
    return { derived: true };
}
"#;

#[tracing::instrument(skip(f), err)]
pub(crate) async fn with_runtime<F, T>(f: F) -> Result<T>
where
    F: for<'js> FnOnce(Ctx<'js>) -> Pin<Box<dyn Future<Output = Result<T>> + 'js>> + Send,
    T: Send + 'static,
{
    let rt = AsyncRuntime::new()?;
    let ctx = AsyncContext::full(&rt).await?;

    let value = ctx.async_with(async move |ctx| f(ctx).await).await?;

    rt.idle().await;

    Ok(value)
}

#[tracing::instrument(skip(ctx), err)]
pub(crate) async fn load_porter_helpers(ctx: Ctx<'_>) -> Result<()> {
    let (_module, promise) = ctx.e(Module::evaluate_def::<
        crate::porter::helpers::js_porter_helpers_rqjs,
        _,
    >(ctx.clone(), "porter-helpers"))?;

    ctx.e(promise.into_future::<()>().await)?;

    Ok(())
}

#[tracing::instrument(skip(ctx, script), err)]
pub(crate) async fn load_porter_module(
    ctx: Ctx<'_>,
    script: impl Into<Vec<u8>>,
) -> Result<Object<'_>> {
    let sdk_module = ctx.e(Module::declare(
        ctx.clone(),
        "porter-sdk",
        PORTER_SDK.as_bytes(),
    ))?;
    let (_, sdk_promise) = ctx.e(sdk_module.eval())?;
    ctx.e(sdk_promise.into_future::<()>().await)?;

    let module = ctx.e(Module::declare(ctx.clone(), "porter.js", script))?;
    let (module, promise) = ctx.e(module.eval())?;
    ctx.e(promise.into_future::<()>().await)?;

    ctx.e(module.namespace())
}

pub(crate) trait JsCtxExt {
    fn e<T>(&self, result: rquickjs::Result<T>) -> Result<T>;
}

impl JsCtxExt for Ctx<'_> {
    fn e<T>(&self, result: rquickjs::Result<T>) -> Result<T> {
        result.map_err(|err| {
            if matches!(err, rquickjs::Error::Exception)
                && let Some(exception) = self.catch().into_object()
            {
                let name: String = exception.get("name").unwrap_or_else(|_| "Error".to_owned());
                let message: String = exception
                    .get("message")
                    .unwrap_or_else(|_| "Unknown error".to_owned());
                let stack: String = exception.get("stack").unwrap_or_default();

                if stack.is_empty() {
                    return CoreError::from_error(CoreError::JavaScriptException, (name, message));
                }
                return CoreError::from_error(
                    CoreError::JavaScriptException,
                    (name, message, stack),
                );
            }
            err.into()
        })
    }
}
