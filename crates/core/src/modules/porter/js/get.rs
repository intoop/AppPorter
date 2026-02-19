use std::collections::HashMap;

use rquickjs::Value;
use serde::de::DeserializeOwned;
use serde_json::Value as JsonValue;

use super::{
    Config, Entries, EntryInput, Metadata,
    runtime::{
        JsResultExt as _, JsRuntime, execute_porter_function, from_js_value, get_script,
        load_porter_module,
    },
};
use crate::{
    porter::InstallOperation,
    prelude::*,
    transaction::task::{Forward, Task},
};

async fn module_export<T: DeserializeOwned + Send + Sync + 'static>(
    porter_name: &str,
    export_name: &str,
) -> Result<T> {
    let script = get_script(porter_name).await?;
    let runtime = JsRuntime::new().await?;

    runtime
        .with(|js_ctx| {
            let module_ns = load_porter_module(&js_ctx, &script, false)?;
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

pub async fn metadata(porter_name: &str) -> Result<Metadata> {
    module_export(porter_name, "metadata").await
}

pub async fn entries(porter_name: &str) -> Result<Entries> {
    module_export(porter_name, "entries").await
}

pub async fn config(porter_name: &str, entry_input: EntryInput) -> Result<Config> {
    let script = get_script(porter_name).await?;
    let entry_json = stringify_for_json_parse(&entry_input)?;
    let call_expr = format!("await fn(JSON.parse({entry_json}))");

    execute_porter_function(porter_name, &script, "config", true, move |_| {
        build_safe_wrapper(&call_expr)
    })
    .await
}

pub async fn plan_install<S: ::std::hash::BuildHasher>(
    porter_name: &str,
    entry_input: EntryInput,
    config_values: HashMap<String, JsonValue, S>,
) -> Result<InstallOperation> {
    let script = get_script(porter_name).await?;
    let entry_json = stringify_for_json_parse(&entry_input)?;
    let config_json = stringify_for_json_parse(&config_values)?;
    let call_expr = format!("await fn(JSON.parse({entry_json}), JSON.parse({config_json}))");

    execute_porter_function(porter_name, &script, "planInstall", true, move |_| {
        build_safe_wrapper(&call_expr)
    })
    .await
}

pub async fn plan_operation(porter_name: &str, func_name: &str) -> Result<Vec<Task<Forward>>> {
    let script = get_script(porter_name).await?;

    execute_porter_function(porter_name, &script, func_name, true, |_| {
        build_safe_wrapper("await fn()")
    })
    .await
}
