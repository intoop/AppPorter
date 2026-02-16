use std::collections::HashMap;

use rquickjs::Value;
use serde_json::Value as JsonValue;

use super::{
    Config, Entries, EntryInput, Metadata,
    runtime::{JsRuntime, execute_porter_function, from_js_value, get_script, load_porter_module},
};
use crate::{
    prelude::*,
    transaction::task::{Forward, Task},
};

pub async fn metadata(porter_name: &str) -> Result<Metadata> {
    let script = get_script(porter_name).await?;
    let runtime = JsRuntime::new().await?;

    runtime
        .with(|js_ctx| {
            let module_ns = load_porter_module(&js_ctx, &script, false)?;
            let metadata_val: Value = module_ns.get("metadata")?;
            from_js_value(&js_ctx, metadata_val)
        })
        .await
}

pub async fn entries(porter_name: &str) -> Result<Entries> {
    let script = get_script(porter_name).await?;
    let runtime = JsRuntime::new().await?;

    runtime
        .with(|js_ctx| {
            let module_ns = load_porter_module(&js_ctx, &script, false)?;
            let entries_val: Value = module_ns.get("entries")?;
            from_js_value(&js_ctx, entries_val)
        })
        .await
}

pub async fn config(porter_name: &str, entry_input: EntryInput) -> Result<Config> {
    let script = get_script(porter_name).await?;
    let entry_json = serde_json::to_string(&serde_json::to_string(&entry_input)?)?;

    execute_porter_function(porter_name, &script, "config", true, |_| {
        format!(
            r"(async (fn) => {{
                try {{
                    return {{ success: true, value: await fn(JSON.parse({entry_json})) }};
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
    })
    .await
}

pub async fn install_plan<S: ::std::hash::BuildHasher>(
    porter_name: &str,
    entry_input: EntryInput,
    config_values: HashMap<String, JsonValue, S>,
    app_id: String,
) -> Result<Vec<Task<Forward>>> {
    let script = get_script(porter_name).await?;
    let entry_json = serde_json::to_string(&serde_json::to_string(&entry_input)?)?;
    let config_json = serde_json::to_string(&serde_json::to_string(&config_values)?)?;

    execute_porter_function(porter_name, &script, "install", true, |_| {
        format!(
            r"(async (fn) => {{
                try {{
                    return {{
                        success: true,
                        value: await fn(JSON.parse({entry_json}), JSON.parse({config_json}), '{app_id}')
                    }};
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
    }).await
}

pub async fn operation_plan(porter_name: &str, func_name: &str) -> Result<Vec<Task<Forward>>> {
    let script = get_script(porter_name).await?;

    execute_porter_function(porter_name, &script, func_name, true, |_| {
        r"(async (fn) => {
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
        })"
        .to_string()
    })
    .await
}
