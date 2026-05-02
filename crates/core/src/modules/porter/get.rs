use std::collections::HashMap;

use anyhow::Context as _;
use rquickjs::{Function, Object, Value};
use serde_json::Value as JsonValue;

use super::runtime::{JsResultExt as _, JsRuntime, load_porter_module};
use crate::{
    entry::{Entries, EntryInput},
    operation::InstallOperation,
    porter::{Config, Metadata, Porter},
    prelude::*,
    transaction::tasks::{CategoryList, Forward},
};

pub(crate) async fn metadata(script: &str) -> Result<Metadata> {
    let runtime = JsRuntime::new().await?;

    runtime
        .with(|js_ctx| {
            let module_ns = load_porter_module(&js_ctx, script, false)?;
            let export_value: Value = module_ns.get("metadata").map_js_error(&js_ctx)?;

            let json_str = js_ctx
                .json_stringify(export_value)
                .map_js_error(&js_ctx)?
                .ok_or_else(|| anyhow!("Porter export 'metadata' is undefined"))?
                .to_string()
                .map_js_error(&js_ctx)?;

            serde_json::from_str(&json_str)
                .with_context(|| format!("Failed to parse metadata: {json_str}"))
        })
        .await
}

pub(crate) async fn entries(script: &str) -> Result<Entries> {
    let runtime = JsRuntime::new().await?;

    runtime
        .with(|js_ctx| {
            let module_ns = load_porter_module(&js_ctx, script, false)?;
            let export_value: Value = module_ns.get("entries").map_js_error(&js_ctx)?;

            let json_str = js_ctx
                .json_stringify(export_value)
                .map_js_error(&js_ctx)?
                .ok_or_else(|| anyhow!("Porter export 'entries' is undefined"))?
                .to_string()
                .map_js_error(&js_ctx)?;

            serde_json::from_str(&json_str)
                .with_context(|| format!("Failed to parse entries: {json_str}"))
        })
        .await
}

pub(crate) async fn select(
    porter: &Porter,
    entry_input: EntryInput,
) -> Result<HashMap<String, JsonValue>> {
    let runtime = JsRuntime::new().await?;

    let has_select = runtime
        .with(|js_ctx| {
            let module_ns = load_porter_module(&js_ctx, porter.script(), true)?;
            Ok::<bool, anyhow::Error>(module_ns.get::<_, Value>("select").is_ok())
        })
        .await?;

    if !has_select {
        return Ok(HashMap::new());
    }

    let entry_json = serde_json::to_string(&entry_input)?;
    let entry_json = serde_json::to_string(&entry_json)?;
    let call_expr = format!("await fn(JSON.parse({entry_json}))");

    let runtime = JsRuntime::new().await?;

    runtime
        .with(move |js_ctx| {
            let module_ns = load_porter_module(&js_ctx, porter.script(), true)
                .with_context(|| format!("Failed to load porter '{}'", porter.id))?;

            let func: Function = module_ns
                .get("select")
                .map_js_error(&js_ctx)
                .with_context(|| format!("Porter '{}' does not export 'select'", porter.id))?;

            let wrapper_code = format!(
                r"(async (fn) => {{
                    try {{
                        return {{ success: true, value: {call_expr} }};
                    }} catch (error) {{
                        return {{
                            success: false,
                            name: error.name || 'Error',
                            message: error.message || String(error),
                            stack: error.stack || ''
                        }};
                    }}
                }})"
            );
            let error_context = format!("Porter '{}' select() failed", porter.id);

            let wrapper_fn: Function = js_ctx.eval(wrapper_code.as_str()).map_js_error(&js_ctx)?;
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
            let json_str = js_ctx
                .json_stringify(result_value)
                .map_js_error(&js_ctx)?
                .ok_or_else(|| {
                    anyhow!(
                        "select() returned undefined — it must return a JSON-serializable value"
                    )
                })?
                .to_string()
                .map_js_error(&js_ctx)?;

            serde_json::from_str(&json_str)
                .with_context(|| format!("Failed to parse select() result: {json_str}"))
        })
        .await
}

pub(crate) async fn config(porter: &Porter) -> Result<Config> {
    let entry_input = porter
        .entry_input
        .as_ref()
        .ok_or_else(|| anyhow!("Missing entry input for getting config"))?;
    let select_results = porter
        .select_results
        .as_ref()
        .ok_or_else(|| anyhow!("Missing select results for getting config"))?;

    let entry_json = serde_json::to_string(entry_input)?;
    let entry_json = serde_json::to_string(&entry_json)?;
    let select_json = serde_json::to_string(select_results)?;
    let select_json = serde_json::to_string(&select_json)?;
    let call_expr = format!("await fn(JSON.parse({entry_json}), JSON.parse({select_json}))");

    let runtime = JsRuntime::new().await?;

    runtime
        .with(move |js_ctx| {
            let module_ns = load_porter_module(&js_ctx, porter.script(), true)
                .with_context(|| format!("Failed to load porter '{}'", porter.id))?;

            let func: Function = module_ns
                .get("config")
                .map_js_error(&js_ctx)
                .with_context(|| format!("Porter '{}' does not export 'config'", porter.id))?;

            let wrapper_code = format!(
                r"(async (fn) => {{
                    try {{
                        return {{ success: true, value: {call_expr} }};
                    }} catch (error) {{
                        return {{
                            success: false,
                            name: error.name || 'Error',
                            message: error.message || String(error),
                            stack: error.stack || ''
                        }};
                    }}
                }})"
            );
            let error_context = format!("Porter '{}' config() failed", porter.id);

            let wrapper_fn: Function = js_ctx.eval(wrapper_code.as_str()).map_js_error(&js_ctx)?;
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
            let json_str = js_ctx
                .json_stringify(result_value)
                .map_js_error(&js_ctx)?
                .ok_or_else(|| {
                    anyhow!(
                        "config() returned undefined — it must return a JSON-serializable value"
                    )
                })?
                .to_string()
                .map_js_error(&js_ctx)?;

            serde_json::from_str(&json_str)
                .with_context(|| format!("Failed to parse config() result: {json_str}"))
        })
        .await
}

pub(crate) async fn plan_install(porter: &Porter) -> Result<InstallOperation> {
    let entry_input = porter
        .entry_input
        .as_ref()
        .ok_or_else(|| anyhow!("Missing entry input for planning install"))?;
    let select_results = porter
        .select_results
        .as_ref()
        .ok_or_else(|| anyhow!("Missing select results for planning install"))?;
    let config_values = porter
        .config_values
        .as_ref()
        .ok_or_else(|| anyhow!("Missing config values for planning install"))?;

    let entry_json = serde_json::to_string(entry_input)?;
    let entry_json = serde_json::to_string(&entry_json)?;
    let select_json = serde_json::to_string(select_results)?;
    let select_json = serde_json::to_string(&select_json)?;
    let config_json = serde_json::to_string(config_values)?;
    let config_json = serde_json::to_string(&config_json)?;
    let call_expr = format!(
        "await fn(JSON.parse({entry_json}), JSON.parse({select_json}), JSON.parse({config_json}))"
    );

    let runtime = JsRuntime::new().await?;

    runtime
        .with(move |js_ctx| {
            let module_ns = load_porter_module(&js_ctx, porter.script(), true)
                .with_context(|| format!("Failed to load porter '{}'", porter.id))?;

            let func: Function = module_ns
                .get("planInstall")
                .map_js_error(&js_ctx)
                .with_context(|| format!("Porter '{}' does not export 'planInstall'", porter.id))?;

            let wrapper_code = format!(
                r"(async (fn) => {{
                    try {{
                        return {{ success: true, value: {call_expr} }};
                    }} catch (error) {{
                        return {{
                            success: false,
                            name: error.name || 'Error',
                            message: error.message || String(error),
                            stack: error.stack || ''
                        }};
                    }}
                }})"
            );
            let error_context = format!("Porter '{}' planInstall() failed", porter.id);

            let wrapper_fn: Function = js_ctx.eval(wrapper_code.as_str()).map_js_error(&js_ctx)?;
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
            let json_str = js_ctx
                .json_stringify(result_value)
                .map_js_error(&js_ctx)?
                .ok_or_else(|| anyhow!("planInstall() returned undefined — it must return a JSON-serializable value"))?
                .to_string()
                .map_js_error(&js_ctx)?;

            serde_json::from_str(&json_str)
                .with_context(|| format!("Failed to parse planInstall() result: {json_str}"))
        })
        .await
}

pub(crate) async fn plan_operation(
    porter: &Porter,
    func_name: &str,
) -> Result<Vec<CategoryList<Forward>>> {
    let runtime = JsRuntime::new().await?;

    runtime
        .with(|js_ctx| {
            let module_ns = load_porter_module(&js_ctx, porter.script(), true)
                .with_context(|| format!("Failed to load porter '{}'", porter.id))?;

            let func: Function = module_ns
                .get(func_name)
                .map_js_error(&js_ctx)
                .with_context(|| format!("Porter '{}' does not export '{func_name}'", porter.id))?;

            let wrapper_code = r"(async (fn) => {
                try {
                    return { success: true, value: await fn() };
                } catch (error) {
                    return {
                        success: false,
                        name: error.name || 'Error',
                        message: error.message || String(error),
                        stack: error.stack || ''
                    };
                }
            })";
            let error_context = format!("Porter '{}' {func_name}() failed", porter.id);

            let wrapper_fn: Function = js_ctx.eval(wrapper_code).map_js_error(&js_ctx)?;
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
            let json_str = js_ctx
                .json_stringify(result_value)
                .map_js_error(&js_ctx)?
                .ok_or_else(|| anyhow!("{func_name}() returned undefined — it must return a JSON-serializable value"))?
                .to_string()
                .map_js_error(&js_ctx)?;

            serde_json::from_str(&json_str)
                .with_context(|| format!("Failed to parse {func_name}() result: {json_str}"))
        })
        .await
}
