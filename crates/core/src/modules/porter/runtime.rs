use std::{future::Future, pin::Pin};

use rquickjs::{AsyncContext, AsyncRuntime, Ctx, Module, Object};

use crate::prelude::*;

pub(crate) async fn with_runtime<F, T>(f: F) -> Result<T>
where
    F: for<'js> FnOnce(Ctx<'js>) -> Pin<Box<dyn Future<Output = Result<T>> + 'js>> + Send,
    T: Send + 'static,
{
    let rt = AsyncRuntime::new()?;
    let ctx = AsyncContext::full(&rt).await?;

    let value = rquickjs::async_with!(ctx => |ctx| { f(ctx).await }).await?;

    rt.idle().await;

    Ok(value)
}

pub(crate) async fn load_porter_helpers<'js>(ctx: Ctx<'js>) -> Result<()> {
    let (_module, promise) = ctx.e(Module::evaluate_def::<
        crate::porter::helpers::js_porter_helpers_rqjs,
        _,
    >(ctx.clone(), "porter-helpers"))?;

    ctx.e(promise.into_future::<()>().await)?;

    Ok(())
}

pub(crate) async fn load_porter_module<'js>(
    ctx: Ctx<'js>,
    script: impl Into<Vec<u8>>,
) -> Result<Object<'js>> {
    let module = ctx.e(Module::declare(ctx.clone(), "porter.js", script))?;
    let (module, promise) = ctx.e(module.eval())?;
    ctx.e(promise.into_future::<()>().await)?;

    ctx.e(module.namespace())
}

pub(crate) trait JsCtxExt<'js> {
    fn e<T>(&self, result: rquickjs::Result<T>) -> Result<T>;
}

impl<'js> JsCtxExt<'js> for Ctx<'js> {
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
                    return anyhow!("{name}: {message}");
                }
                return anyhow!("{name}: {message}\n{stack}");
            }
            anyhow!(err)
        })
    }
}
