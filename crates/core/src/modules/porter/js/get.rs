use std::collections::HashMap;

use rquickjs::Value;
use serde::de::DeserializeOwned;
use serde_json::Value as JsonValue;

use super::runtime::{
    JsResultExt as _, JsRuntime, execute_porter_function, from_js_value, load_porter_module,
};
use crate::{
    moderator::{Entries, EntryInput},
    operation::InstallOperation,
    porter::{Config, Metadata, Porter as _, js::JsPorter},
    prelude::*,
    transaction::task::{Forward, Task},
};

async fn module_export<T: DeserializeOwned + Send + Sync + 'static>(
    porter: &JsPorter,
    export_name: &str,
) -> Result<T> {
    let runtime = JsRuntime::new().await?;

    runtime
        .with(|js_ctx| {
            let module_ns = load_porter_module(&js_ctx, porter.script(), false)?;
            let export_value: Value = module_ns.get(export_name).map_js_error(&js_ctx)?;
            from_js_value(&js_ctx, export_value)
        })
        .await
}

fn stringify_for_json_parse<T: Serialize>(value: &T) -> Result<String> {
    let serialized = serde_json::to_string(value)?;
    serde_json::to_string(&serialized).map_err(Into::into)
}

fn build_safe_wrapper(call_expr: &str) -> String {
    format!(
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
    )
}

pub(crate) async fn metadata(porter: &JsPorter) -> Result<Metadata> {
    module_export(porter, "metadata").await
}

pub(crate) async fn entries(porter: &JsPorter) -> Result<Entries> {
    module_export(porter, "entries").await
}

pub(crate) async fn select(
    porter: &JsPorter,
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

    let entry_json = stringify_for_json_parse(&entry_input)?;
    let call_expr = format!("await fn(JSON.parse({entry_json}))");

    execute_porter_function(&porter.id, porter.script(), "select", true, move |_| {
        build_safe_wrapper(&call_expr)
    })
    .await
}

pub(crate) async fn config(porter: &JsPorter) -> Result<Config> {
    let entry_input = porter
        .entry_input
        .as_ref()
        .ok_or_else(|| anyhow!("Missing entry input for getting config"))?;
    let select_results = porter
        .select_results
        .as_ref()
        .ok_or_else(|| anyhow!("Missing select results for getting config"))?;

    let entry_json = stringify_for_json_parse(entry_input)?;
    let select_json = stringify_for_json_parse(select_results)?;
    let call_expr = format!("await fn(JSON.parse({entry_json}), JSON.parse({select_json}))");

    execute_porter_function(&porter.id, porter.script(), "config", true, move |_| {
        build_safe_wrapper(&call_expr)
    })
    .await
}

pub(crate) async fn plan_install(porter: &JsPorter) -> Result<InstallOperation> {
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

    let entry_json = stringify_for_json_parse(entry_input)?;
    let select_json = stringify_for_json_parse(select_results)?;
    let config_json = stringify_for_json_parse(config_values)?;
    let call_expr = format!(
        "await fn(JSON.parse({entry_json}), JSON.parse({select_json}), JSON.parse({config_json}))"
    );

    execute_porter_function(
        &porter.id,
        porter.script(),
        "planInstall",
        true,
        move |_| build_safe_wrapper(&call_expr),
    )
    .await
}

pub(crate) async fn plan_operation(
    porter: &JsPorter,
    func_name: &str,
) -> Result<Vec<Task<Forward>>> {
    execute_porter_function(&porter.id, porter.script(), func_name, true, |_| {
        build_safe_wrapper("await fn()")
    })
    .await
}
