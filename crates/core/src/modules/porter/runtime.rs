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

pub(super) struct JsRuntime {
    pub(super) context: AsyncContext,
}

pub(super) trait JsResultExt<T> {
    fn map_js_error(self, ctx: &Ctx<'_>) -> Result<T>;
}

impl<T> JsResultExt<T> for rquickjs::Result<T> {
    fn map_js_error(self, ctx: &Ctx<'_>) -> Result<T> {
        self.map_err(|err| {
            if matches!(err, rquickjs::Error::Exception)
                && let Some(exception) = ctx.catch().into_object()
            {
                let name: String = exception
                    .get("name")
                    .unwrap_or_else(|_| "Error".to_string());
                let message: String = exception
                    .get("message")
                    .unwrap_or_else(|_| "Unknown error".to_string());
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
    pub(super) async fn new() -> Result<Self> {
        let resolver = BuiltinResolver::default();
        let loader = BuiltinLoader::default();
        let runtime = AsyncRuntime::new().context("Failed to create QuickJS runtime")?;
        runtime.set_loader(resolver, loader).await;
        let context = AsyncContext::full(&runtime)
            .await
            .context("Failed to create QuickJS context")?;
        Ok(Self { context })
    }

    pub(super) async fn with<F, R>(&self, f: F) -> R
    where
        F: for<'js> FnOnce(Ctx<'js>) -> R + Send,
        R: Send,
    {
        self.context.with(f).await
    }
}

pub(super) fn load_porter_module<'js>(
    js_ctx: &Ctx<'js>,
    porter_script: &str,
    with_helpers: bool,
) -> Result<Object<'js>> {
    if with_helpers {
        register_helpers(js_ctx)?;

        let wrappers_script = build_helper_wrappers_script();
        js_ctx
            .eval::<(), _>(wrappers_script.as_str())
            .map_js_error(js_ctx)?;
    }

    let types_module = build_types_module_script();

    let modules = [
        ("porter-sdk/types", types_module.as_str()),
        ("porter-sdk/config-input", "export {}"),
    ];

    for (name, code) in modules {
        let module = Module::declare(js_ctx.clone(), name, code).map_js_error(js_ctx)?;
        let (_module, promise) = module.eval().map_js_error(js_ctx)?;
        while js_ctx.execute_pending_job() {}
        promise.finish::<()>().map_js_error(js_ctx)?;
    }

    let mut transformed = String::with_capacity(porter_script.len());

    for line in porter_script.lines() {
        if line.contains("porter-sdk/types")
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

    let module = Module::declare(js_ctx.clone(), "porter", transformed).map_js_error(js_ctx)?;
    let (module, promise) = module.eval().map_js_error(js_ctx)?;

    while js_ctx.execute_pending_job() {}
    promise.finish::<()>().map_js_error(js_ctx)?;

    module.namespace().map_js_error(js_ctx)
}
