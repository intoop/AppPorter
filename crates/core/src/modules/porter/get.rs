use std::collections::HashMap;

use anyhow::Context as _;
use rquickjs::{Ctx, Function, Object, Value};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value as JsonValue;

use super::runtime::{JsCtxExt as _, JsRuntime, load_porter_module};
use crate::{
    entry::{Entries, EntryInput},
    operation::InstallOperation,
    porter::{Config, Metadata, Porter},
    prelude::*,
    transaction::tasks::TaskList,
};

pub(crate) async fn identifier(script: &str) -> Result<String> {
    let runtime = JsRuntime::new().await?;

    runtime
        .with(|js_ctx| {
            let module_ns = load_porter_module(&js_ctx, script, false)?;
            load_export_json(
                &js_ctx,
                &module_ns,
                "identifier",
                "Failed to parse metadata",
            )
        })
        .await
}

pub(crate) async fn metadata(script: &str) -> Result<Metadata> {
    let runtime = JsRuntime::new().await?;

    runtime
        .with(|js_ctx| {
            let module_ns = load_porter_module(&js_ctx, script, false)?;
            load_export_json(&js_ctx, &module_ns, "metadata", "Failed to parse metadata")
        })
        .await
}

pub(crate) async fn entries(script: &str) -> Result<Entries> {
    let runtime = JsRuntime::new().await?;

    runtime
        .with(|js_ctx| {
            let module_ns = load_porter_module(&js_ctx, script, false)?;
            load_export_json(&js_ctx, &module_ns, "entries", "Failed to parse entries")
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

    let entry_json = json_parse_arg(&entry_input)?;
    let call_expr = format!("await fn(JSON.parse({entry_json}))");

    let runtime = JsRuntime::new().await?;

    runtime
        .with(move |js_ctx| {
            let module_ns = load_porter_module(&js_ctx, porter.script(), true)
                .with_context(|| format!("Failed to load porter '{}'", porter.identifier))?;

            call_porter_async_export(
                &js_ctx,
                &module_ns,
                &porter.identifier,
                "select",
                &call_expr,
            )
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

    let entry_json = json_parse_arg(entry_input)?;
    let select_json = json_parse_arg(select_results)?;
    let call_expr = format!("await fn(JSON.parse({entry_json}), JSON.parse({select_json}))");

    let runtime = JsRuntime::new().await?;

    runtime
        .with(move |js_ctx| {
            let module_ns = load_porter_module(&js_ctx, porter.script(), true)
                .with_context(|| format!("Failed to load porter '{}'", porter.identifier))?;

            call_porter_async_export(
                &js_ctx,
                &module_ns,
                &porter.identifier,
                "config",
                &call_expr,
            )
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

    let entry_json = json_parse_arg(entry_input)?;
    let select_json = json_parse_arg(select_results)?;
    let config_json = json_parse_arg(config_values)?;
    let call_expr = format!(
        "await fn(JSON.parse({entry_json}), JSON.parse({select_json}), JSON.parse({config_json}))"
    );

    let runtime = JsRuntime::new().await?;

    runtime
        .with(move |js_ctx| {
            let module_ns = load_porter_module(&js_ctx, porter.script(), true)
                .with_context(|| format!("Failed to load porter '{}'", porter.identifier))?;

            call_porter_async_export(
                &js_ctx,
                &module_ns,
                &porter.identifier,
                "planInstall",
                &call_expr,
            )
        })
        .await
}

pub(crate) async fn plan_operation(porter: &Porter, func_name: &str) -> Result<Vec<TaskList>> {
    let runtime = JsRuntime::new().await?;

    runtime
        .with(|js_ctx| {
            let module_ns = load_porter_module(&js_ctx, porter.script(), true)
                .with_context(|| format!("Failed to load porter '{}'", porter.identifier))?;

            call_porter_async_export(
                &js_ctx,
                &module_ns,
                &porter.identifier,
                func_name,
                "await fn()",
            )
        })
        .await
}

fn json_parse_arg<T: Serialize>(value: &T) -> Result<String> {
    let json = serde_json::to_string(value)?;
    serde_json::to_string(&json).map_err(Into::into)
}

fn deserialize_js_value<'js, T>(
    js_ctx: &Ctx<'js>,
    value: Value<'js>,
    undefined_message: &str,
    parse_error_prefix: &str,
) -> Result<T>
where
    T: DeserializeOwned,
{
    let json_str = js_ctx
        .e(js_ctx.json_stringify(value))?
        .ok_or_else(|| anyhow!(undefined_message.to_owned()))?;
    let json_str = js_ctx.e(json_str.to_string())?;

    serde_json::from_str(&json_str).with_context(|| format!("{parse_error_prefix}: {json_str}"))
}

fn load_export_json<'js, T>(
    js_ctx: &Ctx<'js>,
    module_ns: &Object<'js>,
    export_name: &str,
    parse_error_prefix: &str,
) -> Result<T>
where
    T: DeserializeOwned,
{
    let export_value: Value = js_ctx.e(module_ns.get(export_name))?;
    let undefined_message = format!("Porter export '{export_name}' is undefined");
    deserialize_js_value(js_ctx, export_value, &undefined_message, parse_error_prefix)
}

fn call_porter_async_export<'js, T>(
    js_ctx: &Ctx<'js>,
    module_ns: &Object<'js>,
    porter_id: &str,
    export_name: &str,
    call_expr: &str,
) -> Result<T>
where
    T: DeserializeOwned,
{
    let func: Function = js_ctx
        .e(module_ns.get(export_name))
        .with_context(|| format!("Porter '{porter_id}' does not export '{export_name}'"))?;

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
    let error_context = format!("Porter '{porter_id}' {export_name}() failed");

    let wrapper_fn: Function = js_ctx.e(js_ctx.eval(wrapper_code.as_str()))?;
    let result: Value = js_ctx.e(wrapper_fn.call((func,)))?;

    let promise = result
        .into_promise()
        .ok_or_else(|| anyhow!("Wrapper did not return a promise"))?;

    while js_ctx.execute_pending_job() {}
    let result_obj: Object = js_ctx.e(promise.finish())?;

    let success: bool = js_ctx.e(result_obj.get("success"))?;

    if !success {
        let name: String = js_ctx
            .e(result_obj.get("name"))
            .unwrap_or_else(|_| "Error".to_owned());
        let message: String = js_ctx
            .e(result_obj.get("message"))
            .unwrap_or_else(|_| "Unknown error".to_owned());
        let stack: String = js_ctx.e(result_obj.get("stack")).unwrap_or_default();

        let error_msg = if stack.is_empty() {
            format!("{error_context}\n{name}: {message}")
        } else {
            format!("{error_context}\n{name}: {message}\n{stack}")
        };
        return Err(anyhow!("{error_msg}"));
    }

    let result_value: Value = js_ctx.e(result_obj.get("value"))?;
    let undefined_message =
        format!("{export_name}() returned undefined — it must return a JSON-serializable value");
    let parse_error_prefix = format!("Failed to parse {export_name}() result");
    deserialize_js_value(
        js_ctx,
        result_value,
        &undefined_message,
        &parse_error_prefix,
    )
}
