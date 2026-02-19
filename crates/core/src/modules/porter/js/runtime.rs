use std::fmt::Write as _;

use anyhow::Context as _;
use rquickjs::{
    AsyncContext, AsyncRuntime, Ctx, Exception, Function, Module, Object, Value,
    loader::{BuiltinLoader, BuiltinResolver},
};
use serde::de::DeserializeOwned;
use utils::compile::to_js;

use crate::prelude::*;

pub(super) struct JsRuntime {
    pub(super) context: AsyncContext,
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
        let globals = js_ctx.globals();

        let console = Object::new(js_ctx.clone())?;
        console.set("log", Function::new(js_ctx.clone(), |_msg: String| {})?)?;
        globals.set("console", console)?;

        globals.set(
            "getFileMetadata",
            Function::new(
                js_ctx.clone(),
                |ctx: Ctx<'_>, path: String| -> rquickjs::Result<String> {
                    tokio::task::block_in_place(|| {
                        tokio::runtime::Handle::current().block_on(async {
                            crate::transaction::helper::get_file_metadata(&path)
                                .await
                                .map(|m| {
                                    serde_json::to_string(&m).unwrap_or_else(|_| "{}".to_string())
                                })
                                .map_err(|e| {
                                    ctx.throw(Exception::from_message(ctx.clone(), &e).map_or_else(
                                        |_| Value::new_undefined(ctx.clone()),
                                        Exception::into_value,
                                    ))
                                })
                        })
                    })
                },
            )?,
        )?;

        globals.set(
            "extract",
            Function::new(
                js_ctx.clone(),
                |ctx: Ctx<'_>,
                 archive_path: String,
                 selected_path: String,
                 password: Option<String>|
                 -> rquickjs::Result<String> {
                    tokio::task::block_in_place(|| {
                        tokio::runtime::Handle::current().block_on(async {
                            crate::transaction::helper::extract_file(
                                &archive_path,
                                &selected_path,
                                password.as_deref(),
                            )
                            .await
                            .map(|p| p.to_string_lossy().to_string())
                            .map_err(|e| {
                                ctx.throw(Exception::from_message(ctx.clone(), &e).map_or_else(
                                    |_| Value::new_undefined(ctx.clone()),
                                    Exception::into_value,
                                ))
                            })
                        })
                    })
                },
            )?,
        )?;

        globals.set(
            "getLibrary",
            Function::new(
                js_ctx.clone(),
                |ctx: Ctx<'_>, library_path: Option<String>| -> rquickjs::Result<String> {
                    tokio::task::block_in_place(|| {
                        tokio::runtime::Handle::current().block_on(async {
                            crate::transaction::helper::get_library(library_path.as_deref())
                                .await
                                .map(|p| p.to_string_lossy().to_string())
                                .map_err(|e| {
                                    ctx.throw(Exception::from_message(ctx.clone(), &e).map_or_else(
                                        |_| Value::new_undefined(ctx.clone()),
                                        Exception::into_value,
                                    ))
                                })
                        })
                    })
                },
            )?,
        )?;

        globals.set(
            "joinPaths",
            Function::new(js_ctx.clone(), |path1: String, path2: String| -> String {
                crate::transaction::helper::join_paths(&path1, &path2)
                    .to_string_lossy()
                    .to_string()
            })?,
        )?;

        js_ctx.eval::<(), _>(
            r"
        const __originalGetFileMetadata = globalThis.getFileMetadata;
        globalThis.getFileMetadata = async function(path) {
            return JSON.parse(__originalGetFileMetadata(path));
        };
        const __originalExtract = globalThis.extract;
        globalThis.extract = async function(archive_path, selected_path, password) {
            return __originalExtract(archive_path, selected_path, password);
        };
        const __originalGetLibrary = globalThis.getLibrary;
        globalThis.getLibrary = async function(library_path) {
            return __originalGetLibrary(library_path);
        };
        ",
        )?;
    }

    let types_module = r"
    export const getFileMetadata = (...args) => globalThis.getFileMetadata(...args);
    export const extract = (...args) => globalThis.extract(...args);
    export const getLibrary = (...args) => globalThis.getLibrary(...args);
    export const joinPaths = (...args) => globalThis.joinPaths(...args);
    ";

    let modules = [
        ("porter-sdk/types", types_module),
        ("porter-sdk/config-input", "export {}"),
    ];

    for (name, code) in modules {
        let module = Module::declare(js_ctx.clone(), name, code)?;
        let (_module, promise) = module.eval()?;
        while js_ctx.execute_pending_job() {}
        promise.finish::<()>()?;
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

    let module = Module::declare(js_ctx.clone(), "porter", transformed)?;
    let (module, promise) = module.eval()?;

    while js_ctx.execute_pending_job() {}
    promise.finish::<()>()?;

    Ok(module.namespace()?)
}

pub(super) fn from_js_value<'js, T: DeserializeOwned>(
    js_ctx: &Ctx<'js>,
    value: Value<'js>,
) -> Result<T> {
    let json_str = js_ctx
        .json_stringify(value)?
        .ok_or_else(|| anyhow!("Failed to stringify JS value"))?
        .to_string()?;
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
                .with_context(|| format!("Porter '{porter_name}' does not export '{func_name}'"))?;

            let wrapper_code = wrapper_builder(porter_name);
            let error_context = format!("Porter '{porter_name}' {func_name}() failed");

            let wrapper_fn: Function = js_ctx.eval(wrapper_code.as_str())?;
            let result: Value = wrapper_fn.call((func,))?;

            let promise = result
                .into_promise()
                .ok_or_else(|| anyhow!("Wrapper did not return a promise"))?;

            while js_ctx.execute_pending_job() {}
            let result_obj: Object = promise.finish().context("Promise execution failed")?;

            let success: bool = result_obj.get("success")?;

            if !success {
                let name: String = result_obj
                    .get("name")
                    .unwrap_or_else(|_| "Error".to_string());
                let message: String = result_obj
                    .get("message")
                    .unwrap_or_else(|_| "Unknown error".to_string());
                let stack: String = result_obj.get("stack").unwrap_or_default();

                let error_msg = if stack.is_empty() {
                    format!("{error_context}\n{name}: {message}")
                } else {
                    format!("{error_context}\n{name}: {message}\n{stack}")
                };
                return Err(anyhow!("{error_msg}"));
            }

            let result_value: Value = result_obj.get("value")?;
            from_js_value(&js_ctx, result_value)
        })
        .await
}
