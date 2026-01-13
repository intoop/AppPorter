use rquickjs::{Context, Runtime};

use super::{Metadata, Task};
use crate::prelude::*;

const JS_PRELUDE: &str = r"
globalThis.Archive = {
    extract: (archive_path, destination_path, password = null) => ({ archive: { extract: { archive_path, destination_path, password } } })
};
globalThis.Dir = {
    copy: (from, to) => ({ dir: { copy: { from, to } } }),
    move: (from, to) => ({ dir: { move: { from, to } } }),
    delete: (path) => ({ dir: { delete: { path } } })
};
globalThis.PathShim = {
    add: (path) => ({ path_shim: { add: { path } } }),
    delete: (path) => ({ path_shim: { delete: { path } } })
};
globalThis.Registry = {
    create: (path, value_name, value_data) => ({ registry: { create: { path, value_name, value_data } } }),
    remove: (path, value_name) => ({ registry: { remove: { path, value_name } } })
};
globalThis.Shortcut = {
    create: (shortcut_dir_path, shortcut_name, shortcut_icon_path, target_path) => ({
        shortcut: { create: { shortcut_dir_path, shortcut_name, shortcut_icon_path, target_path } }
    }),
    delete: (shortcut_dir_path, shortcut_name) => ({
        shortcut: { delete: { shortcut_dir_path, shortcut_name } }
    })
};
globalThis.RegistryKeyPath = {
    uninstall: (scope, id) => ({ uninstall: { scope, id } }),
    custom: (path) => ({ custom: path })
};
globalThis.ShortcutPath = {
    desktop: 'desktop',
    library: 'library',
    start_up: 'start_up',
    start_menu: (scope, id) => ({ start_menu: { scope, id } }),
    custom: (path) => ({ custom: path })
};
";

pub fn execute_porter(script: &str, func_name: &str) -> Result<Vec<Task>> {
    let runtime = Runtime::new()?;
    let ctx = Context::full(&runtime)?;
    ctx.with(|js_ctx| -> Result<Vec<Task>> {
        let globals = js_ctx.globals();

        let console = rquickjs::Object::new(js_ctx.clone())?;
        console.set(
            "log",
            rquickjs::Function::new(js_ctx.clone(), |msg: String| {
                println!("[JS]: {msg}");
            })?,
        )?;
        globals.set("console", console)?;

        js_ctx.eval::<(), _>(JS_PRELUDE)?;
        js_ctx.eval::<(), _>(script)?;

        let func: rquickjs::Function = globals
            .get(func_name)
            .map_err(|_| anyhow!("Function {func_name} not found"))?;

        let result: rquickjs::Value = func.call(())?;

        let result_json: String = js_ctx
            .json_stringify(result)?
            .ok_or_else(|| anyhow!("Porter returned undefined"))?
            .to_string()?;

        let tasks: Vec<Task> = serde_json::from_str(&result_json)?;
        Ok(tasks)
    })
}

pub fn extract_metadata(script: &str) -> Result<Metadata> {
    let runtime = Runtime::new()?;
    let ctx = Context::full(&runtime)?;
    ctx.with(|js_ctx| -> Result<Metadata> {
        js_ctx.eval::<(), _>(script)?;

        let metadata_val: rquickjs::Value = js_ctx.globals().get("metadata")?;
        let metadata_json: String = js_ctx
            .json_stringify(metadata_val)?
            .ok_or_else(|| anyhow!("metadata not found"))?
            .to_string()?;

        let metadata: Metadata = serde_json::from_str(&metadata_json)?;
        Ok(metadata)
    })
}

pub fn extract_inputs(script: &str) -> Result<Metadata> {
    let runtime = Runtime::new()?;
    let ctx = Context::full(&runtime)?;
    ctx.with(|js_ctx| -> Result<Metadata> {
        js_ctx.eval::<(), _>(script)?;

        let parameters_val: rquickjs::Value = js_ctx.globals().get("parameters")?;
        let parameters_json: String = js_ctx
            .json_stringify(parameters_val)?
            .ok_or_else(|| anyhow!("parameters not found"))?
            .to_string()?;

        let parameters: Metadata = serde_json::from_str(&parameters_json)?;
        Ok(parameters)
    })
}
