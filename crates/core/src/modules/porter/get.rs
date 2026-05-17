use anyhow::Context as _;
use rquickjs::{Ctx, Function, Object, Value};
use serde::de::DeserializeOwned;
use serde_json::Value as JsonValue;

use super::runtime::{JsCtxExt as _, JsRuntime, load_porter_module};
use crate::{
    draft::{Draft, PlanConfigResult},
    entry::{Entries, EntryInput},
    operation::{
        InstallOperation, ModifyOperation, Operation, RepairOperation, UninstallOperation,
        UpdateOperation,
    },
    porter::{ConfigResult, Metadata, Porter},
    prelude::*,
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

pub(crate) async fn config(porter: &Porter, entry_input: EntryInput) -> Result<ConfigResult> {
    let entry_json = json_parse_arg(&entry_input)?;
    let call_expr = format!("await operation.config(JSON.parse({entry_json}))");

    let runtime = JsRuntime::new().await?;

    runtime
        .with(move |js_ctx| {
            let module_ns = load_porter_module(&js_ctx, porter.script(), true)
                .with_context(|| format!("Failed to load porter '{}'", porter.identifier))?;

            call_porter_async_operation(
                &js_ctx,
                &module_ns,
                &porter.identifier,
                "Install",
                "config",
                &call_expr,
            )
        })
        .await
}

pub(crate) async fn plan_operation(draft: Draft) -> Result<Operation> {
    let plan = OperationPlan::from_draft(draft)?;
    let runtime = JsRuntime::new().await?;

    runtime
        .with(move |js_ctx| {
            let module_ns = load_porter_module(&js_ctx, plan.porter.script(), true)
                .with_context(|| format!("Failed to load porter '{}'", plan.porter.identifier))?;

            match plan.kind {
                OperationPlanKind::Install { call_expr } => {
                    let mut operation: InstallOperation = call_porter_async_operation(
                        &js_ctx,
                        &module_ns,
                        &plan.porter.identifier,
                        "Install",
                        "plan",
                        &call_expr,
                    )?;
                    operation.new_app.porter_id = plan.porter.identifier;
                    operation.new_app.porter_version = plan.porter.metadata.version;
                    operation.new_app.porter_entries = plan.porter.entries;
                    Ok(operation.into())
                }
                OperationPlanKind::Uninstall { app_id, call_expr } => {
                    let tasks = call_porter_async_operation(
                        &js_ctx,
                        &module_ns,
                        &plan.porter.identifier,
                        "Uninstall",
                        "plan",
                        &call_expr,
                    )?;
                    Ok(UninstallOperation {
                        app_id,
                        derived: true,
                        tasks,
                    }
                    .into())
                }
                OperationPlanKind::Update { app_id, call_expr } => {
                    let tasks = call_porter_async_operation(
                        &js_ctx,
                        &module_ns,
                        &plan.porter.identifier,
                        "Update",
                        "plan",
                        &call_expr,
                    )?;
                    Ok(UpdateOperation {
                        app_id,
                        derived: true,
                        tasks,
                    }
                    .into())
                }
                OperationPlanKind::Modify { app_id, call_expr } => {
                    let tasks = call_porter_async_operation(
                        &js_ctx,
                        &module_ns,
                        &plan.porter.identifier,
                        "Modify",
                        "plan",
                        &call_expr,
                    )?;
                    Ok(ModifyOperation {
                        app_id,
                        derived: true,
                        tasks,
                    }
                    .into())
                }
                OperationPlanKind::Repair { app_id, call_expr } => {
                    let tasks = call_porter_async_operation(
                        &js_ctx,
                        &module_ns,
                        &plan.porter.identifier,
                        "Repair",
                        "plan",
                        &call_expr,
                    )?;
                    Ok(RepairOperation {
                        app_id,
                        derived: true,
                        tasks,
                    }
                    .into())
                }
            }
        })
        .await
}

struct OperationPlan {
    porter: Porter,
    kind: OperationPlanKind,
}

enum OperationPlanKind {
    Install { call_expr: String },
    Uninstall { app_id: String, call_expr: String },
    Update { app_id: String, call_expr: String },
    Modify { app_id: String, call_expr: String },
    Repair { app_id: String, call_expr: String },
}

impl OperationPlan {
    fn from_draft(draft: Draft) -> Result<Self> {
        match draft {
            Draft::Install(draft) => {
                let entry_input = draft
                    .entry_input
                    .context("Install draft is missing entry input")?;
                let config_result = draft
                    .config_result
                    .context("Install draft is missing config result")?;

                Ok(Self {
                    porter: draft.porter,
                    kind: OperationPlanKind::Install {
                        call_expr: install_plan_call_expr(&entry_input, &config_result)?,
                    },
                })
            }
            Draft::Uninstall(draft) => Ok(Self {
                kind: OperationPlanKind::Uninstall {
                    call_expr: managed_operation_plan_call_expr(
                        &draft.app_id,
                        draft.config_result.as_ref(),
                    )?,
                    app_id: draft.app_id,
                },
                porter: draft.porter,
            }),
            Draft::Update(draft) => Ok(Self {
                kind: OperationPlanKind::Update {
                    call_expr: managed_operation_plan_call_expr(
                        &draft.app_id,
                        draft.config_result.as_ref(),
                    )?,
                    app_id: draft.app_id,
                },
                porter: draft.porter,
            }),
            Draft::Modify(draft) => Ok(Self {
                kind: OperationPlanKind::Modify {
                    call_expr: managed_operation_plan_call_expr(
                        &draft.app_id,
                        draft.config_result.as_ref(),
                    )?,
                    app_id: draft.app_id,
                },
                porter: draft.porter,
            }),
            Draft::Repair(draft) => Ok(Self {
                kind: OperationPlanKind::Repair {
                    call_expr: managed_operation_plan_call_expr(
                        &draft.app_id,
                        draft.config_result.as_ref(),
                    )?,
                    app_id: draft.app_id,
                },
                porter: draft.porter,
            }),
        }
    }
}

fn install_plan_call_expr(
    entry_input: &EntryInput,
    config_result: &PlanConfigResult,
) -> Result<String> {
    let entry_json = json_parse_arg(entry_input)?;
    let config_json = json_parse_arg(&config_result.config)?;
    let state_json = json_parse_arg(&config_result.state)?;
    Ok(format!(
        "await operation.plan(JSON.parse({entry_json}), JSON.parse({config_json}), JSON.parse({state_json}))"
    ))
}

fn managed_operation_plan_call_expr(
    app_id: &str,
    config_result: Option<&PlanConfigResult>,
) -> Result<String> {
    let app_id_json = json_parse_arg(app_id)?;
    let (config_json, state_json) = match config_result {
        Some(config_result) => (
            json_parse_arg(&config_result.config)?,
            json_parse_arg(&config_result.state)?,
        ),
        None => (json_parse_arg(&JsonValue::Null)?, json_parse_arg(&JsonValue::Null)?),
    };

    Ok(format!(
        "await operation.plan(JSON.parse({app_id_json}), JSON.parse({config_json}), JSON.parse({state_json}))"
    ))
}

fn json_parse_arg<T: Serialize + ?Sized>(value: &T) -> Result<String> {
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

fn call_porter_async_operation<'js, T>(
    js_ctx: &Ctx<'js>,
    module_ns: &Object<'js>,
    porter_id: &str,
    class_name: &str,
    method_name: &str,
    call_expr: &str,
) -> Result<T>
where
    T: DeserializeOwned,
{
    let operation_class: Function = js_ctx
        .e(module_ns.get(class_name))
        .with_context(|| format!("Porter '{porter_id}' does not export '{class_name}'"))?;

    let wrapper_code = format!(
        r"(async (OperationClass) => {{
            try {{
                const operation = new OperationClass();
                if (typeof operation.{method_name} !== 'function') {{
                    throw new TypeError('{class_name}.{method_name} is not a function');
                }}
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
    let error_context = format!("Porter '{porter_id}' {class_name}.{method_name}() failed");

    let wrapper_fn: Function = js_ctx.e(js_ctx.eval(wrapper_code.as_str()))?;
    let result: Value = js_ctx.e(wrapper_fn.call((operation_class,)))?;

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
    let undefined_message = format!(
        "{class_name}.{method_name}() returned undefined - it must return a JSON-serializable value"
    );
    let parse_error_prefix = format!("Failed to parse {class_name}.{method_name}() result");
    deserialize_js_value(
        js_ctx,
        result_value,
        &undefined_message,
        &parse_error_prefix,
    )
}
