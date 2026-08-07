use rquickjs::{
    Ctx,
    function::{Async, Func, This},
};
use serde::de::DeserializeOwned;
use serde_json::Value as JsonValue;
use tokio::sync::{mpsc, oneshot};

use crate::{
    input::InputValue,
    operation::{
        InstallOperation, ModifyOperation, Operation, RepairOperation, UninstallOperation,
        UpdateOperation,
    },
    plugin::{
        Ext as _,
        config::{Config, ConfigValue},
        porter::Porter,
        runtime::{JsCtxExt as _, with_runtime},
    },
    prelude::*,
    transaction::task::TaskList,
};

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ConfigPagePayload {
    pub id: Uuid,
    pub config: Config,
}

#[derive(Debug)]
pub struct ConfigPageRequest {
    pub payload: ConfigPagePayload,
    pub response: oneshot::Sender<ConfigValue>,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ConfigValuePayload {
    pub id: Uuid,
    pub config_value: ConfigValue,
}

#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum Draft {
    Install(Box<InstallDraft>),
    Uninstall(Box<UninstallDraft>),
    Repair(Box<RepairDraft>),
    Modify(Box<ModifyDraft>),
    Update(Box<UpdateDraft>),
}

impl Draft {
    #[tracing::instrument(skip(self), err)]
    pub async fn config(
        &self,
        tx_config_page: mpsc::Sender<ConfigPageRequest>,
    ) -> Result<ConfigValue> {
        let (porter, operation_name, input) = match self {
            Draft::Install(install) => (
                &install.porter,
                "install",
                serde_json::to_value(&install.input_value)?,
            ),
            Draft::Uninstall(uninstall) => (
                &uninstall.porter,
                "uninstall",
                serde_json::to_value(uninstall.instance_id)?,
            ),
            Draft::Repair(repair) => (
                &repair.porter,
                "repair",
                serde_json::to_value(repair.instance_id)?,
            ),
            Draft::Modify(modify) => (
                &modify.porter,
                "modify",
                serde_json::to_value(modify.instance_id)?,
            ),
            Draft::Update(update) => (
                &update.porter,
                "update",
                serde_json::to_value(update.instance_id)?,
            ),
        };

        let script = porter.script.clone();

        let config_state = with_runtime(|ctx| {
            Box::pin(async move {
                config_page_bridge(&ctx, tx_config_page)?;
                Porter::load_api(ctx.clone()).await?;

                let ns = Porter::load_module(ctx.clone(), script).await?;
                let porter: rquickjs::Object = ctx.e(ns.get("default"))?;
                let operation: rquickjs::Object = ctx.e(porter.get(operation_name))?;
                let config_fn: Option<rquickjs::Function> = ctx.e(operation.get("config"))?;

                let Some(config_fn) = config_fn else {
                    return Err(CoreError::ConfigFnUnavailable);
                };
                let args = serde_json::json!({
                    "inputValue": input,
                });
                let args = rquickjs_serde::to_value(ctx.clone(), args)?;

                let fn_promise: rquickjs::Promise =
                    ctx.e(config_fn.call((This(operation), args)))?;
                let value = ctx.e(fn_promise.into_future().await)?;

                let config_state: ConfigValue = rquickjs_serde::from_value(value)?;

                Ok::<ConfigValue, CoreError>(config_state)
            })
        })
        .await?;

        Ok(config_state)
    }

    #[tracing::instrument(skip(self), err)]
    pub async fn plan_operation(self) -> Result<Operation> {
        let (porter, operation_name, input, instance_id, config_value) = match self.clone() {
            Draft::Install(install) => (
                install.porter,
                "install",
                serde_json::to_value(&install.input_value)?,
                install.instance_id,
                install.config_value,
            ),
            Draft::Uninstall(uninstall) => (
                uninstall.porter,
                "uninstall",
                serde_json::to_value(&uninstall.instance_id)?,
                uninstall.instance_id,
                uninstall.config_value,
            ),
            Draft::Repair(repair) => (
                repair.porter,
                "repair",
                serde_json::to_value(&repair.instance_id)?,
                repair.instance_id,
                repair.config_value,
            ),
            Draft::Modify(modify) => (
                modify.porter,
                "modify",
                serde_json::to_value(&modify.instance_id)?,
                modify.instance_id,
                modify.config_value,
            ),
            Draft::Update(update) => (
                update.porter,
                "update",
                serde_json::to_value(&update.instance_id)?,
                update.instance_id,
                update.config_value,
            ),
        };

        let script = porter.script.clone();

        let operation = with_runtime(|ctx| {
            Box::pin(async move {
                Porter::load_api(ctx.clone()).await?;

                let ns = Porter::load_module(ctx.clone(), script).await?;
                let porter_definition: rquickjs::Object = ctx.e(ns.get("default"))?;
                let operation_definition: rquickjs::Object =
                    ctx.e(porter_definition.get(operation_name))?;
                let derived: Option<bool> = ctx.e(operation_definition.get("derived"))?;
                let derived = derived.unwrap_or(false);
                let plan_fn: rquickjs::Function = ctx.e(operation_definition.get("plan"))?;

                let tasks: Vec<TaskList> = if derived { todo!() } else { Vec::new() };
                let args = serde_json::json!({
                    "inputValue": input,
                    "configValue": config_value,
                    "instanceId": instance_id,
                    "tasks": tasks,
                });
                let args = rquickjs_serde::to_value(ctx.clone(), args)?;

                let fn_promise: rquickjs::Promise =
                    ctx.e(plan_fn.call((This(operation_definition), args)))?;
                let value = ctx.e(fn_promise.into_future().await)?;

                let operation: Operation = match self {
                    Draft::Install(_) => {
                        let mut operation: InstallOperation = from_js_json_value(value)?;
                        operation.porter = porter;
                        Operation::Install(Box::new(operation))
                    }
                    Draft::Uninstall(_) => {
                        let mut operation: UninstallOperation = from_js_json_value(value)?;
                        operation.derived = derived;
                        operation.porter = porter;
                        Operation::Uninstall(Box::new(operation))
                    }
                    Draft::Repair(_) => {
                        let mut operation: RepairOperation = from_js_json_value(value)?;
                        operation.derived = derived;
                        operation.porter = porter;
                        Operation::Repair(Box::new(operation))
                    }
                    Draft::Modify(_) => {
                        let mut operation: ModifyOperation = from_js_json_value(value)?;
                        operation.porter = porter;
                        Operation::Modify(Box::new(operation))
                    }
                    Draft::Update(_) => {
                        let mut operation: UpdateOperation = from_js_json_value(value)?;
                        operation.porter = porter;
                        Operation::Update(Box::new(operation))
                    }
                };

                Ok::<Operation, CoreError>(operation)
            })
        })
        .await?;

        Ok(operation)
    }
}

#[tracing::instrument(skip(ctx, tx_config_page), err)]
fn config_page_bridge(
    ctx: &Ctx<'_>,
    tx_config_page: mpsc::Sender<ConfigPageRequest>,
) -> Result<()> {
    let define_config_page = Func::from(Async(move |config: rquickjs::Value<'_>| {
        let tx_config_page = tx_config_page.clone();
        let config = rquickjs_serde::from_value(config).map_err(|err| {
            rquickjs::Error::new_from_js_message(
                "config page value",
                "config page value",
                err.to_string(),
            )
        });
        async move {
            let config: Config = config?;
            let id = Uuid::new_v4();
            let (tx_config_value, rx_config_value) = oneshot::channel();
            let request = ConfigPageRequest {
                payload: ConfigPagePayload { id, config },
                response: tx_config_value,
            };

            tx_config_page.send(request).await.map_err(|_| {
                rquickjs::Error::new_from_js_message(
                    "config page request",
                    "config page response",
                    "config page receiver was dropped",
                )
            })?;

            let config_value = rx_config_value.await.map_err(|_| {
                rquickjs::Error::new_from_js_message(
                    "config page response",
                    "config value",
                    "config page response sender was dropped",
                )
            })?;

            let value = serde_json::to_string(&config_value).map_err(|err| {
                rquickjs::Error::new_from_js_message("config page value", "json", err.to_string())
            })?;

            Ok::<String, rquickjs::Error>(value)
        }
    }));

    ctx.e(ctx
        .globals()
        .set("__appporterDefineConfigPage", define_config_page))?;

    Ok(())
}

fn from_js_json_value<T: DeserializeOwned>(value: rquickjs::Value<'_>) -> Result<T> {
    let json_value: JsonValue = rquickjs_serde::from_value(value)?;
    Ok(serde_json::from_value(json_value)?)
}

#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct InstallDraft {
    pub(crate) porter: Porter,
    pub(crate) instance_id: Uuid,
    pub(crate) input_value: Option<InputValue>,
    pub(crate) config_value: Option<ConfigValue>,
}

#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct UninstallDraft {
    pub(crate) porter: Porter,
    pub(crate) instance_id: Uuid,
    pub(crate) config_value: Option<ConfigValue>,
}

#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RepairDraft {
    pub(crate) porter: Porter,
    pub(crate) instance_id: Uuid,
    pub(crate) config_value: Option<ConfigValue>,
}

#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ModifyDraft {
    pub(crate) porter: Porter,
    pub(crate) instance_id: Uuid,
    pub(crate) config_value: Option<ConfigValue>,
}

#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDraft {
    pub(crate) porter: Porter,
    pub(crate) instance_id: Uuid,
    pub(crate) config_value: Option<ConfigValue>,
}
