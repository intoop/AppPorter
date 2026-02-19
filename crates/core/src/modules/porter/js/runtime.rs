use std::fmt::Write as _;

use anyhow::Context as _;
use rquickjs::{
    AsyncContext, AsyncRuntime, Ctx, Function, Module, Object, Value,
    loader::{BuiltinLoader, BuiltinResolver},
};
use serde::de::DeserializeOwned;
use utils::compile::to_js;

use super::helpers::{build_helper_wrappers_script, build_types_module_script, register_helpers};
use crate::prelude::*;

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
                let name: String = exception.get("name").unwrap_or_else(|_| "Error".to_string());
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

pub(super) async fn get_script(porter_name: &str) -> Result<String> {
    let porter_path = std::env::current_exe()
        .context("Failed to get current executable path")?
        .parent()
        .ok_or_else(|| anyhow!("Failed to get parent directory of current executable"))?
        .join("porters")
        .join(format!("{porter_name}.ts"));
    tokio::fs::read_to_string(&porter_path)
        .await
        .with_context(|| format!("Failed to read porter script: {}", porter_path.display()))
}

pub(super) fn load_porter_module<'js>(
    js_ctx: &Ctx<'js>,
    script: &str,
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

    let js_code = to_js(script)?;
    let mut transformed = String::with_capacity(js_code.len());

    for line in js_code.lines() {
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

pub(super) fn from_js_value<'js, T: DeserializeOwned>(
    js_ctx: &Ctx<'js>,
    value: Value<'js>,
) -> Result<T> {
    let json_str = js_ctx
        .json_stringify(value)
        .map_js_error(js_ctx)?
        .ok_or_else(|| anyhow!("Failed to stringify JS value"))?
        .to_string()
        .map_js_error(js_ctx)?;
    serde_json::from_str(&json_str).with_context(|| format!("Failed to parse: {json_str}"))
}

pub(super) async fn execute_porter_function<T, F>(
    porter_name: &str,
    script: &str,
    func_name: &str,
    with_helpers: bool,
    wrapper_builder: F,
) -> Result<T>
where
    T: DeserializeOwned + Send,
    F: FnOnce(&str) -> String + Send,
{
    let runtime = JsRuntime::new().await?;

    runtime
        .with(|js_ctx| {
            let module_ns = load_porter_module(&js_ctx, script, with_helpers)
                .with_context(|| format!("Failed to load porter '{porter_name}'"))?;

            let func: Function = module_ns
                .get(func_name)
                .map_js_error(&js_ctx)
                .with_context(|| format!("Porter '{porter_name}' does not export '{func_name}'"))?;

            let wrapper_code = wrapper_builder(porter_name);
            let error_context = format!("Porter '{porter_name}' {func_name}() failed");

            let wrapper_fn: Function = js_ctx
                .eval(wrapper_code.as_str())
                .map_js_error(&js_ctx)?;
            let result: Value = wrapper_fn.call((func,)).map_js_error(&js_ctx)?;

            let promise = result
                .into_promise()
                .ok_or_else(|| anyhow!("Wrapper did not return a promise"))?;

            while js_ctx.execute_pending_job() {}
            let result_obj: Object = promise.finish().map_js_error(&js_ctx)?;

            let success: bool = result_obj.get("success").map_js_error(&js_ctx)?;

            if !success {
                let name: String = result_obj
                    .get("name")
                    .map_js_error(&js_ctx)
                    .unwrap_or_else(|_| "Error".to_string());
                let message: String = result_obj
                    .get("message")
                    .map_js_error(&js_ctx)
                    .unwrap_or_else(|_| "Unknown error".to_string());
                let stack: String = result_obj
                    .get("stack")
                    .map_js_error(&js_ctx)
                    .unwrap_or_default();

                let error_msg = if stack.is_empty() {
                    format!("{error_context}\n{name}: {message}")
                } else {
                    format!("{error_context}\n{name}: {message}\n{stack}")
                };
                return Err(anyhow!("{error_msg}"));
            }

            let result_value: Value = result_obj.get("value").map_js_error(&js_ctx)?;
            from_js_value(&js_ctx, result_value)
        })
        .await
}
