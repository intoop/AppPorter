use std::{future::Future, pin::Pin};

use rquickjs::{AsyncContext, AsyncRuntime, Ctx};

use crate::prelude::*;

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
