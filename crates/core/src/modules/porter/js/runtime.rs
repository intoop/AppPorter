use std::{collections::HashMap, fmt::Write as _};

use appporter_utils::compile::to_js;
use rquickjs::{
    Context, Module, Runtime,
    loader::{BuiltinLoader, BuiltinResolver},
};
use serde_json::Value as JsonValue;

use super::{Config, Entries, EntryInput, Metadata};
use crate::{prelude::*, transaction::Task};

fn setup_helper_functions(js_ctx: &rquickjs::Ctx) -> Result<()> {
    let globals = js_ctx.globals();

    let console = rquickjs::Object::new(js_ctx.clone())?;
    console.set(
        "log",
        rquickjs::Function::new(js_ctx.clone(), |msg: String| {
            println!("[JS]: {msg}");
        })?,
    )?;
    globals.set("console", console)?;

    globals.set(
        "getFileMetadata",
        rquickjs::Function::new(js_ctx.clone(), |path: String| -> String {
            tokio::task::block_in_place(|| {
                let handle = match tokio::runtime::Handle::try_current() {
                    Ok(handle) => handle,
                    Err(error) => {
                        eprintln!("[JS]: failed to get current runtime handle: {error}");
                        return "{}".to_string();
                    }
                };
                let metadata =
                    handle.block_on(crate::transaction::helper::get_file_metadata(&path));
                match metadata {
                    Ok(metadata) => match serde_json::to_string(&metadata) {
                        Ok(json) => json,
                        Err(error) => {
                            eprintln!("[JS]: failed to serialize metadata: {error}");
                            "{}".to_string()
                        }
                    },
                    Err(error) => {
                        eprintln!("[JS]: failed to get file metadata: {error}");
                        "{}".to_string()
                    }
                }
            })
        })?,
    )?;

    globals.set(
        "extract",
        rquickjs::Function::new(
            js_ctx.clone(),
            |archive_path: String, selected_path: String, password: Option<String>| -> String {
                tokio::task::block_in_place(|| {
                    let handle = match tokio::runtime::Handle::try_current() {
                        Ok(handle) => handle,
                        Err(error) => {
                            eprintln!("[JS]: failed to get current runtime handle: {error}");
                            return String::new();
                        }
                    };
                    let result = handle.block_on(crate::transaction::helper::extract(
                        &archive_path,
                        &selected_path,
                        password.as_deref(),
                    ));
                    match result {
                        Ok(path) => path.to_string_lossy().to_string(),
                        Err(error) => {
                            eprintln!("[JS]: failed to extract archive: {error}");
                            String::new()
                        }
                    }
                })
            },
        )?,
    )?;

    globals.set(
        "getLibrary",
        rquickjs::Function::new(js_ctx.clone(), |library_path: Option<String>| -> String {
            tokio::task::block_in_place(|| {
                let handle = match tokio::runtime::Handle::try_current() {
                    Ok(handle) => handle,
                    Err(error) => {
                        eprintln!("[JS]: failed to get current runtime handle: {error}");
                        return String::new();
                    }
                };
                let result = handle.block_on(crate::transaction::helper::get_library(
                    library_path.as_deref(),
                ));
                match result {
                    Ok(path) => path.to_string_lossy().to_string(),
                    Err(error) => {
                        eprintln!("[JS]: failed to get library path: {error}");
                        String::new()
                    }
                }
            })
        })?,
    )?;

    globals.set(
        "joinPaths",
        rquickjs::Function::new(js_ctx.clone(), |path1: String, path2: String| -> String {
            let result = crate::transaction::helper::join_paths(&path1, &path2);
            result.to_string_lossy().to_string()
        })?,
    )?;

    js_ctx.eval::<(), _>(
        r"
        const _getFileMetadata = globalThis.getFileMetadata;
        const _extract = globalThis.extract;
        const _getLibrary = globalThis.getLibrary;
        const _joinPaths = globalThis.joinPaths;

        globalThis.getFileMetadata = async function(path) {
            const json = _getFileMetadata(path);
            return JSON.parse(json);
        };

        globalThis.extract = async function(archive_path, selected_path, password) {
            return _extract(archive_path, selected_path, password);
        };

        globalThis.getLibrary = async function(library_path) {
            return _getLibrary(library_path);
        };

        globalThis.joinPaths = function(path1, path2) {
            return _joinPaths(path1, path2);
        };
        ",
    )?;

    Ok(())
}

fn rewrite_porter_imports(js_code: &str) -> String {
    let mut out = String::with_capacity(js_code.len());

    for line in js_code.lines() {
        if line.contains("porter-sdk/types")
            && let (Some(start), Some(end)) = (line.find('{'), line.rfind('}'))
        {
            let names = line[start + 1..end].trim();
            let indent: String = line.chars().take_while(|c| c.is_whitespace()).collect();
            let _ = writeln!(out, "{indent}const {{ {names} }} = globalThis;");
            continue;
        }

        if line.contains("porter-sdk/config-input") {
            continue;
        }

        out.push_str(line);
        out.push('\n');
    }

    out
}

fn declare_porter_sdk_modules(js_ctx: &rquickjs::Ctx) -> Result<()> {
    let types_module = r"
    export const getFileMetadata = (...args) => globalThis.getFileMetadata(...args);
    export const extract = (...args) => globalThis.extract(...args);
    export const getLibrary = (...args) => globalThis.getLibrary(...args);
    export const joinPaths = (...args) => globalThis.joinPaths(...args);
    ";

    let module = Module::declare(js_ctx.clone(), "porter-sdk/types", types_module)?;
    let (_module, promise) = module.eval()?;
    while js_ctx.execute_pending_job() {}
    promise.finish::<()>()?;

    let module = Module::declare(js_ctx.clone(), "porter-sdk/config-input", "export {}")?;
    let (_module, promise) = module.eval()?;
    while js_ctx.execute_pending_job() {}
    promise.finish::<()>()?;

    Ok(())
}

pub async fn execute_porter(porter_name: &str, func_name: &str) -> Result<Vec<Task>> {
    let script = get_script(porter_name).await?;

    let resolver = BuiltinResolver::default();
    let loader = BuiltinLoader::default();
    let runtime = Runtime::new()?;
    runtime.set_loader(resolver, loader);

    let ctx = Context::full(&runtime)?;
    ctx.with(|js_ctx| -> Result<Vec<Task>> {
        setup_helper_functions(&js_ctx)?;
        declare_porter_sdk_modules(&js_ctx)?;

        let js_code = to_js(&script)?;
        let js_code = rewrite_porter_imports(&js_code);

        let module = Module::declare(js_ctx.clone(), "porter", js_code)?;
        let (module, promise) = module.eval()?;

        while js_ctx.execute_pending_job() {}
        promise.finish::<()>()?;

        let module_ns = module.namespace()?;
        let func: rquickjs::Function = module_ns.get(func_name)?;

        let result: rquickjs::Value = func.call(())?;

        let result = if result.is_promise() {
            let promise: rquickjs::Promise = result
                .into_promise()
                .ok_or_else(|| anyhow!("Porter returned a non-promise value"))?;
            while js_ctx.execute_pending_job() {}
            promise.finish::<rquickjs::Value>()?
        } else {
            result
        };

        let result_json: String = js_ctx
            .json_stringify(result)?
            .ok_or_else(|| anyhow!("Porter returned undefined"))?
            .to_string()?;

        let tasks: Vec<Task> = serde_json::from_str(&result_json)?;
        Ok(tasks)
    })
}

pub async fn extract_metadata(porter_name: &str) -> Result<Metadata> {
    let script = get_script(porter_name).await?;

    let resolver = BuiltinResolver::default();
    let loader = BuiltinLoader::default();
    let runtime = Runtime::new()?;
    runtime.set_loader(resolver, loader);

    let ctx = Context::full(&runtime)?;
    ctx.with(|js_ctx| -> Result<Metadata> {
        declare_porter_sdk_modules(&js_ctx)?;
        let js_code = to_js(&script)?;
        let js_code = rewrite_porter_imports(&js_code);
        println!("{js_code}");

        let module = Module::declare(js_ctx.clone(), "porter", js_code)?;
        let (module, promise) = module.eval()?;

        while js_ctx.execute_pending_job() {}
        promise.finish::<()>()?;

        let module_ns = module.namespace()?;
        let metadata_val: rquickjs::Value = module_ns.get("metadata")?;

        let metadata_json: String = js_ctx
            .json_stringify(metadata_val)?
            .ok_or_else(|| anyhow!("metadata not found"))?
            .to_string()?;

        let metadata: Metadata = serde_json::from_str(&metadata_json)?;
        Ok(metadata)
    })
}

pub async fn extract_entries(porter_name: &str) -> Result<Entries> {
    let script = get_script(porter_name).await?;

    let resolver = BuiltinResolver::default();
    let loader = BuiltinLoader::default();
    let runtime = Runtime::new()?;
    runtime.set_loader(resolver, loader);

    let ctx = Context::full(&runtime)?;
    ctx.with(|js_ctx| -> Result<Entries> {
        declare_porter_sdk_modules(&js_ctx)?;
        let js_code = to_js(&script)?;
        let js_code = rewrite_porter_imports(&js_code);

        let module = Module::declare(js_ctx.clone(), "porter", js_code)?;
        let (module, promise) = module.eval()?;

        while js_ctx.execute_pending_job() {}
        promise.finish::<()>()?;

        let module_ns = module.namespace()?;
        let entries_val: rquickjs::Value = module_ns.get("entries")?;

        let entries_json: String = js_ctx
            .json_stringify(entries_val)?
            .ok_or_else(|| anyhow!("entries not found"))?
            .to_string()?;

        let entries: Entries = serde_json::from_str(&entries_json)?;
        Ok(entries)
    })
}

pub async fn execute_config(porter_name: &str, entry_input: EntryInput) -> Result<Config> {
    let script = get_script(porter_name).await?;

    let resolver = BuiltinResolver::default();
    let loader = BuiltinLoader::default();
    let runtime = Runtime::new()?;
    runtime.set_loader(resolver, loader);

    let ctx = Context::full(&runtime)?;
    ctx.with(|js_ctx| -> Result<Config> {
        setup_helper_functions(&js_ctx)?;
        declare_porter_sdk_modules(&js_ctx)?;

        let js_code = to_js(&script)?;
        let js_code = rewrite_porter_imports(&js_code);

        let module = Module::declare(js_ctx.clone(), "porter", js_code)?;
        let (module, promise) = module.eval()?;

        while js_ctx.execute_pending_job() {}
        promise.finish::<()>()?;

        let module_ns = module.namespace()?;
        let func: rquickjs::Function = module_ns.get("config")?;

        let entry_json = serde_json::to_string(&entry_input)?;
        let entry_literal = serde_json::to_string(&entry_json)?;
        let entry_value: rquickjs::Value = js_ctx.eval(format!("JSON.parse({entry_literal})"))?;

        let result: rquickjs::Value = func.call((entry_value,))?;

        let result = if result.is_promise() {
            let promise: rquickjs::Promise = result
                .into_promise()
                .ok_or_else(|| anyhow!("Config function did not return a promise value"))?;
            while js_ctx.execute_pending_job() {}
            promise.finish::<rquickjs::Value>()?
        } else {
            result
        };

        let result_json: String = js_ctx
            .json_stringify(result)?
            .ok_or_else(|| anyhow!("Config returned undefined"))?
            .to_string()?;

        let config: Config = serde_json::from_str(&result_json)?;
        Ok(config)
    })
}

pub async fn execute_install(
    porter_name: &str,
    entry_input: EntryInput,
    config_values: HashMap<String, JsonValue>,
    app_id: String,
) -> Result<Vec<Task>> {
    let script = get_script(porter_name).await?;

    let resolver = BuiltinResolver::default();
    let loader = BuiltinLoader::default();
    let runtime = Runtime::new()?;
    runtime.set_loader(resolver, loader);

    let ctx = Context::full(&runtime)?;
    ctx.with(|js_ctx| -> Result<Vec<Task>> {
        setup_helper_functions(&js_ctx)?;
        declare_porter_sdk_modules(&js_ctx)?;

        let js_code = to_js(&script)?;
        let js_code = rewrite_porter_imports(&js_code);

        let module = Module::declare(js_ctx.clone(), "porter", js_code)?;
        let (module, promise) = module.eval()?;

        while js_ctx.execute_pending_job() {}
        promise.finish::<()>()?;

        let module_ns = module.namespace()?;
        let func: rquickjs::Function = module_ns.get("install")?;

        let entry_json = serde_json::to_string(&entry_input)?;
        let entry_literal = serde_json::to_string(&entry_json)?;
        let entry_value: rquickjs::Value = js_ctx.eval(format!("JSON.parse({entry_literal})"))?;

        let config_json = serde_json::to_string(&config_values)?;
        let config_literal = serde_json::to_string(&config_json)?;
        let config_value: rquickjs::Value = js_ctx.eval(format!("JSON.parse({config_literal})"))?;

        println!("Calling install function with:");
        println!("  entry_input: {}", entry_json);
        println!("  config_values: {}", config_json);
        println!("  app_id: {}", app_id);

        let result: rquickjs::Value = func.call((entry_value, config_value, app_id.clone()))
            .map_err(|e| anyhow!("Error calling install function: {}", e))?;

        let result = if result.is_promise() {
            let promise: rquickjs::Promise = result
                .into_promise()
                .ok_or_else(|| anyhow!("Porter returned a non-promise value"))?;
            while js_ctx.execute_pending_job() {}
            promise.finish::<rquickjs::Value>()
                .map_err(|e| anyhow!("Error waiting for install promise: {}", e))?
        } else {
            result
        };

        let result_json: String = js_ctx
            .json_stringify(result)?
            .ok_or_else(|| anyhow!("Porter returned undefined"))?
            .to_string()?;

        println!("Tasks JSON from porter: {}", result_json);
        let tasks: Vec<Task> = serde_json::from_str(&result_json)?;
        Ok(tasks)
    })
}

async fn get_script(porter_name: &str) -> Result<String> {
    let porter_path = std::env::current_exe()?
        .parent()
        .ok_or(anyhow!(
            "Failed to get parent directory of current executable"
        ))?
        .join("porters")
        .join(format!("{porter_name}.ts"));
    let script = tokio::fs::read_to_string(&porter_path).await?;

    Ok(script)
}
