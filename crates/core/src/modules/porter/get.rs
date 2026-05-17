use anyhow::Context as _;
use rquickjs::{Ctx, Function, Object, Value};
use serde::de::DeserializeOwned;
use serde_json::Value as JsonValue;

use super::runtime::{JsCtxExt as _, JsRuntime, load_porter_module};
use crate::{
    draft::Draft,
    entry::{Entries, EntryInput},
    operation::{
        InstallOperation, ModifyOperation, Operation, RepairOperation, UninstallOperation,
        UpdateOperation,
    },
    porter::{ConfigResult, ConfigState, Metadata, Porter},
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

pub(crate) async fn validate_operations(script: &str) -> Result<()> {
    let runtime = JsRuntime::new().await?;

    runtime
        .with(|js_ctx| {
            let module_ns = load_porter_module(&js_ctx, script, false)?;
            let operations = load_operations_object(&js_ctx, &module_ns)?;

            let install = load_operation_definition(
                &js_ctx,
                &operations,
                "install",
                DerivedSupport::NotSupported,
            )?;
            let uninstall = load_operation_definition(
                &js_ctx,
                &operations,
                "uninstall",
                DerivedSupport::Supported,
            )?;

            if !matches!(install, OperationDefinition::Class(_)) {
                return Err(anyhow!(
                    "Porter operations.install must be an operation class"
                ));
            }

            if matches!(uninstall, OperationDefinition::Unsupported) {
                return Err(anyhow!("Porter operations.uninstall is required"));
            }

            validate_optional_operation(&js_ctx, &operations, "repair", DerivedSupport::Supported)?;
            validate_optional_operation(
                &js_ctx,
                &operations,
                "modify",
                DerivedSupport::NotSupported,
            )?;
            validate_optional_operation(
                &js_ctx,
                &operations,
                "update",
                DerivedSupport::NotSupported,
            )?;

            Ok(())
        })
        .await
}

pub(crate) async fn config(porter: &Porter, entry_input: EntryInput) -> Result<ConfigState> {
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
                "install",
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
                        "install",
                        "plan",
                        &call_expr,
                    )?;
                    operation.new_app.porter_id = plan.porter.identifier;
                    operation.new_app.porter_version = plan.porter.metadata.version;
                    operation.new_app.porter_entries = plan.porter.entries;
                    Ok(Operation::Install(Box::new(operation)))
                }
                OperationPlanKind::Uninstall { app_id, call_expr } => {
                    let (derived, tasks) = plan_managed_operation(
                        &js_ctx,
                        &module_ns,
                        &plan.porter.identifier,
                        "uninstall",
                        DerivedSupport::Supported,
                        &call_expr,
                    )?;
                    Ok(Operation::Uninstall(Box::new(UninstallOperation {
                        app_id,
                        derived,
                        tasks,
                    })))
                }
                OperationPlanKind::Repair { app_id, call_expr } => {
                    let (derived, tasks) = plan_managed_operation(
                        &js_ctx,
                        &module_ns,
                        &plan.porter.identifier,
                        "repair",
                        DerivedSupport::Supported,
                        &call_expr,
                    )?;
                    Ok(Operation::Repair(Box::new(RepairOperation {
                        app_id,
                        derived,
                        tasks,
                    })))
                }
                OperationPlanKind::Modify { app_id, call_expr } => {
                    let tasks = call_porter_async_operation(
                        &js_ctx,
                        &module_ns,
                        &plan.porter.identifier,
                        "modify",
                        "plan",
                        &call_expr,
                    )?;
                    Ok(Operation::Modify(Box::new(ModifyOperation {
                        app_id,
                        tasks,
                    })))
                }
                OperationPlanKind::Update { app_id, call_expr } => {
                    let tasks = call_porter_async_operation(
                        &js_ctx,
                        &module_ns,
                        &plan.porter.identifier,
                        "update",
                        "plan",
                        &call_expr,
                    )?;
                    Ok(Operation::Update(Box::new(UpdateOperation {
                        app_id,
                        tasks,
                    })))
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
    Repair { app_id: String, call_expr: String },
    Modify { app_id: String, call_expr: String },
    Update { app_id: String, call_expr: String },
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
        }
    }
}

fn install_plan_call_expr(
    entry_input: &EntryInput,
    config_result: &ConfigResult,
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
    config_result: Option<&ConfigResult>,
) -> Result<String> {
    let app_id_json = json_parse_arg(app_id)?;
    let (config_json, state_json) = match config_result {
        Some(config_result) => (
            json_parse_arg(&config_result.config)?,
            json_parse_arg(&config_result.state)?,
        ),
        None => (
            json_parse_arg(&JsonValue::Null)?,
            json_parse_arg(&JsonValue::Null)?,
        ),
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
    operation_name: &str,
    method_name: &str,
    call_expr: &str,
) -> Result<T>
where
    T: DeserializeOwned,
{
    let operations = load_operations_object(js_ctx, module_ns)?;
    let operation_class = match load_operation_definition(
        js_ctx,
        &operations,
        operation_name,
        DerivedSupport::NotSupported,
    )? {
        OperationDefinition::Class(operation_class) => operation_class,
        OperationDefinition::Derived => {
            return Err(anyhow!(
                "Porter '{porter_id}' operations.{operation_name} cannot be derived here"
            ));
        }
        OperationDefinition::Unsupported => {
            return Err(anyhow!(
                "Porter '{porter_id}' does not support operations.{operation_name}"
            ));
        }
    };

    let wrapper_code = format!(
        r"(async (OperationClass) => {{
            try {{
                const operation = new OperationClass();
                if (typeof operation.{method_name} !== 'function') {{
                    throw new TypeError('operations.{operation_name}.{method_name} is not a function');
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
    let error_context =
        format!("Porter '{porter_id}' operations.{operation_name}.{method_name}() failed");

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
        "operations.{operation_name}.{method_name}() returned undefined - it must return a JSON-serializable value"
    );
    let parse_error_prefix =
        format!("Failed to parse operations.{operation_name}.{method_name}() result");
    deserialize_js_value(
        js_ctx,
        result_value,
        &undefined_message,
        &parse_error_prefix,
    )
}

fn plan_managed_operation<'js>(
    js_ctx: &Ctx<'js>,
    module_ns: &Object<'js>,
    porter_id: &str,
    operation_name: &str,
    derived_support: DerivedSupport,
    call_expr: &str,
) -> Result<(bool, Vec<crate::transaction::tasks::TaskList>)> {
    let operations = load_operations_object(js_ctx, module_ns)?;

    match load_operation_definition(js_ctx, &operations, operation_name, derived_support)? {
        OperationDefinition::Class(_) => {
            let tasks = call_porter_async_operation(
                js_ctx,
                module_ns,
                porter_id,
                operation_name,
                "plan",
                call_expr,
            )?;
            Ok((false, tasks))
        }
        OperationDefinition::Derived => Ok((true, Vec::new())),
        OperationDefinition::Unsupported => Err(anyhow!(
            "Porter '{porter_id}' does not support operations.{operation_name}"
        )),
    }
}

#[derive(Clone, Copy)]
enum DerivedSupport {
    Supported,
    NotSupported,
}

enum OperationDefinition<'js> {
    Class(Function<'js>),
    Derived,
    Unsupported,
}

fn load_operations_object<'js>(js_ctx: &Ctx<'js>, module_ns: &Object<'js>) -> Result<Object<'js>> {
    let operations_value: Value = js_ctx.e(module_ns.get("operations"))?;

    operations_value
        .into_object()
        .ok_or_else(|| anyhow!("Porter export 'operations' must be an object"))
}

fn load_operation_definition<'js>(
    js_ctx: &Ctx<'js>,
    operations: &Object<'js>,
    operation_name: &str,
    derived_support: DerivedSupport,
) -> Result<OperationDefinition<'js>> {
    let value: Value = js_ctx.e(operations.get(operation_name))?;

    if value.is_undefined() {
        return Ok(OperationDefinition::Unsupported);
    }

    if value.is_function() {
        let function = value.into_function().ok_or_else(|| {
            anyhow!("Porter operations.{operation_name} must be an operation class")
        })?;
        return Ok(OperationDefinition::Class(function));
    }

    if let Some(object) = value.into_object() {
        let derived_value: Value = js_ctx.e(object.get("derived"))?;
        let derived = if derived_value.is_undefined() {
            false
        } else {
            js_ctx.e(derived_value.get::<bool>())?
        };

        if derived {
            if matches!(derived_support, DerivedSupport::Supported) {
                return Ok(OperationDefinition::Derived);
            }

            return Err(anyhow!(
                "Porter operations.{operation_name} does not support derived operation definitions"
            ));
        }
    }

    Err(anyhow!(
        "Porter operations.{operation_name} must be an operation class"
    ))
}

fn validate_optional_operation<'js>(
    js_ctx: &Ctx<'js>,
    operations: &Object<'js>,
    operation_name: &str,
    derived_support: DerivedSupport,
) -> Result<()> {
    let definition =
        load_operation_definition(js_ctx, operations, operation_name, derived_support)?;

    if matches!(definition, OperationDefinition::Unsupported) {
        return Ok(());
    }

    Ok(())
}
