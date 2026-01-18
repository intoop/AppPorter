use appporter_utils::compile::to_js;
use rquickjs::{
    Context, Module, Runtime,
    loader::{BuiltinLoader, BuiltinResolver},
};

use super::{Entries, Metadata};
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
            let metadata = tokio::runtime::Runtime::new()
                .unwrap()
                .block_on(crate::transaction::helper::get_file_metadata(&path));
            serde_json::to_string(&metadata).unwrap()
        })?,
    )?;

    globals.set(
        "extract",
        rquickjs::Function::new(
            js_ctx.clone(),
            |archive_path: String, selected_path: String, password: Option<String>| -> String {
                let result = tokio::runtime::Runtime::new().unwrap().block_on(
                    crate::transaction::helper::extract(
                        &archive_path,
                        &selected_path,
                        password.as_deref(),
                    ),
                );
                result.to_string_lossy().to_string()
            },
        )?,
    )?;

    globals.set(
        "getLibrary",
        rquickjs::Function::new(js_ctx.clone(), |library_path: Option<String>| -> String {
            let result = tokio::runtime::Runtime::new().unwrap().block_on(
                crate::transaction::helper::get_library(library_path.as_deref()),
            );
            result.to_string_lossy().to_string()
        })?,
    )?;

    globals.set(
        "joinPaths",
        rquickjs::Function::new(js_ctx.clone(), |path1: String, path2: String| -> String {
            let result = tokio::runtime::Runtime::new()
                .unwrap()
                .block_on(crate::transaction::helper::join_paths(&path1, &path2));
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

        globalThis.joinPaths = async function(path1, path2) {
            return _joinPaths(path1, path2);
        };
        ",
    )?;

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

        let js_code = to_js(&script)?;

        let module = Module::declare(js_ctx.clone(), "porter", js_code)?;
        let (module, promise) = module.eval()?;

        while js_ctx.execute_pending_job() {}
        promise.finish::<()>()?;

        let module_ns = module.namespace()?;
        let func: rquickjs::Function = module_ns.get(func_name)?;

        let result: rquickjs::Value = func.call(())?;

        let result = if result.is_promise() {
            let promise: rquickjs::Promise = result.into_promise().unwrap();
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
        let js_code = to_js(&script)?;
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
        let js_code = to_js(&script)?;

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
