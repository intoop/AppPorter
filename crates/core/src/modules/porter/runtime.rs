use std::fmt::Write as _;

use anyhow::Context as _;
use rquickjs::{
    AsyncContext, AsyncRuntime, Ctx, Module, Object,
    loader::{BuiltinLoader, BuiltinResolver},
};

use crate::{
    porter::helpers::{
        build_helper_wrappers_script, build_types_module_script, definitions::register_helpers,
    },
    prelude::*,
};

pub(crate) struct JsRuntime {
    pub(crate) context: AsyncContext,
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

impl JsRuntime {
    pub(crate) async fn new() -> Result<Self> {
        let resolver = BuiltinResolver::default();
        let loader = BuiltinLoader::default();
        let runtime = AsyncRuntime::new().context("Failed to create QuickJS runtime")?;
        runtime.set_loader(resolver, loader).await;
        let context = AsyncContext::full(&runtime)
            .await
            .context("Failed to create QuickJS context")?;
        Ok(Self { context })
    }

    pub(crate) async fn with<F, R>(&self, f: F) -> R
    where
        F: for<'js> FnOnce(Ctx<'js>) -> R + Send,
        R: Send,
    {
        self.context.with(f).await
    }
}

pub(crate) fn load_porter_module<'js>(
    js_ctx: &Ctx<'js>,
    porter_script: &str,
    with_helpers: bool,
) -> Result<Object<'js>> {
    if with_helpers {
        register_helpers(js_ctx)?;

        let wrappers_script = build_helper_wrappers_script();
        js_ctx.e(js_ctx.eval::<(), _>(wrappers_script.as_str()))?;
    }

    let types_module = build_types_module_script();

    let modules = [
        ("porter-sdk/types", types_module.as_str()),
        ("porter-sdk/config-input", "export {}"),
    ];

    for (name, code) in modules {
        let module = js_ctx.e(Module::declare(js_ctx.clone(), name, code))?;
        let (_module, promise) = js_ctx.e(module.eval())?;
        while js_ctx.execute_pending_job() {}
        js_ctx.e(promise.finish::<()>())?;
    }

    let mut transformed = String::with_capacity(porter_script.len());

    for line in porter_script.lines() {
        if (line.contains("porter-sdk/types") || is_porter_sdk_import(line))
            && let (Some(start), Some(end)) = (line.find('{'), line.rfind('}'))
        {
            let names = line[start + 1..end].trim();
            let indent: String = line.chars().take_while(|c| c.is_whitespace()).collect();
            let _ = writeln!(transformed, "{indent}const {{ {names} }} = globalThis;");
            continue;
        }

        if line.contains("porter-sdk/config-input") {
            continue;
        }

        transformed.push_str(line);
        transformed.push('\n');
    }

    let module = js_ctx.e(Module::declare(js_ctx.clone(), "porter", transformed))?;
    let (module, promise) = js_ctx.e(module.eval())?;

    while js_ctx.execute_pending_job() {}
    js_ctx.e(promise.finish::<()>())?;

    js_ctx.e(module.namespace())
}

fn is_porter_sdk_import(line: &str) -> bool {
    (line.contains("from \"porter-sdk\"") || line.contains("from 'porter-sdk'"))
        && !line.contains("porter-sdk/")
}
