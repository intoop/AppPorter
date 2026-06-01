pub use inner::{Draft, InstallDraft, ModifyDraft, RepairDraft, UninstallDraft, UpdateDraft};

mod inner {
    use anyhow::Context as _;
    use rquickjs::function::This;
    use serde::de::DeserializeOwned;
    use serde_json::Value as JsonValue;

    use crate::{
        entry::EntryInput,
        operation::{
            InstallOperation, ModifyOperation, Operation, RepairOperation, UninstallOperation,
            UpdateOperation,
        },
        porter::{
            ConfigResult, ConfigState, Porter,
            runtime::{JsCtxExt as _, load_porter_helpers, load_porter_module, with_runtime},
        },
        prelude::*,
    };

    #[derive(Debug, Clone, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub enum Draft {
        Install(Box<InstallDraft>),
        Uninstall(Box<UninstallDraft>),
        Repair(Box<RepairDraft>),
        Modify(Box<ModifyDraft>),
        Update(Box<UpdateDraft>),
    }

    impl Draft {
        pub async fn config(&self) -> Result<ConfigState> {
            let (porter, class_name, input) = match self {
                Draft::Install(install) => (
                    &install.porter,
                    "Install",
                    serde_json::to_value(&install.entry_input)
                        .context("Failed to convert install entry input")?,
                ),
                Draft::Uninstall(uninstall) => (
                    &uninstall.porter,
                    "Uninstall",
                    serde_json::to_value(&uninstall.app_id)
                        .context("Failed to convert uninstall app id")?,
                ),
                Draft::Repair(repair) => (
                    &repair.porter,
                    "Repair",
                    serde_json::to_value(&repair.app_id)
                        .context("Failed to convert repair app id")?,
                ),
                Draft::Modify(modify) => (
                    &modify.porter,
                    "Modify",
                    serde_json::to_value(&modify.app_id)
                        .context("Failed to convert modify app id")?,
                ),
                Draft::Update(update) => (
                    &update.porter,
                    "Update",
                    serde_json::to_value(&update.app_id)
                        .context("Failed to convert update app id")?,
                ),
            };

            let script = porter.script.clone();

            let config_state = with_runtime(|ctx| {
                Box::pin(async move {
                    load_porter_helpers(ctx.clone()).await?;
                    let ns = load_porter_module(ctx.clone(), script).await?;
                    let class_ctor: rquickjs::function::Constructor = ctx.e(ns.get(class_name))?;
                    let instance: rquickjs::Object = ctx.e(class_ctor.construct(()))?;
                    let config_fn: rquickjs::Function = ctx.e(instance.get("config"))?;
                    let input = rquickjs_serde::to_value(ctx.clone(), input)?;
                    let fn_promise: rquickjs::Promise =
                        ctx.e(config_fn.call((This(instance), input)))?;
                    let value = ctx.e(fn_promise.into_future().await)?;

                    let config_state: ConfigState = rquickjs_serde::from_value(value)?;

                    Ok::<ConfigState, anyhow::Error>(config_state)
                })
            })
            .await?;

            Ok(config_state)
        }

        pub async fn plan_operation(self) -> Result<Operation> {
            let (porter, class_name, input, config_result) = match self.clone() {
                Draft::Install(install) => (
                    install.porter,
                    "Install",
                    serde_json::to_value(&install.entry_input)
                        .context("Failed to convert install entry input")?,
                    install.config_result,
                ),
                Draft::Uninstall(uninstall) => (
                    uninstall.porter,
                    "Uninstall",
                    serde_json::to_value(&uninstall.app_id)
                        .context("Failed to convert uninstall app id")?,
                    uninstall.config_result,
                ),
                Draft::Repair(repair) => (
                    repair.porter,
                    "Repair",
                    serde_json::to_value(&repair.app_id)
                        .context("Failed to convert repair app id")?,
                    repair.config_result,
                ),
                Draft::Modify(modify) => (
                    modify.porter,
                    "Modify",
                    serde_json::to_value(&modify.app_id)
                        .context("Failed to convert modify app id")?,
                    modify.config_result,
                ),
                Draft::Update(update) => (
                    update.porter,
                    "Update",
                    serde_json::to_value(&update.app_id)
                        .context("Failed to convert update app id")?,
                    update.config_result,
                ),
            };
            let (config, state) = config_result.map_or_else(
                || {
                    (
                        JsonValue::Object(serde_json::Map::default()),
                        JsonValue::Null,
                    )
                },
                |config_result| (config_result.config, config_result.state),
            );

            let script = porter.script.clone();

            let operation = with_runtime(|ctx| {
                Box::pin(async move {
                    load_porter_helpers(ctx.clone()).await?;
                    let ns = load_porter_module(ctx.clone(), script).await?;
                    let class_ctor: rquickjs::function::Constructor = ctx.e(ns.get(class_name))?;
                    let instance: rquickjs::Object = ctx.e(class_ctor.construct(()))?;
                    let plan_fn: rquickjs::Function = ctx.e(instance.get("plan"))?;
                    let input = rquickjs_serde::to_value(ctx.clone(), input)?;
                    let config = rquickjs_serde::to_value(ctx.clone(), config)?;
                    let state = rquickjs_serde::to_value(ctx.clone(), state)?;
                    let fn_promise: rquickjs::Promise =
                        ctx.e(plan_fn.call((This(instance), input, config, state)))?;
                    let value = ctx.e(fn_promise.into_future().await)?;

                    let operation: Operation = match self {
                        Draft::Install(_) => {
                            let mut operation: InstallOperation = from_js_json_value(value)
                                .context("Failed to deserialize install operation")?;
                            operation.porter = porter;
                            Operation::Install(Box::new(operation))
                        }
                        Draft::Uninstall(_) => {
                            let mut operation: UninstallOperation = from_js_json_value(value)
                                .context("Failed to deserialize uninstall operation")?;
                            operation.porter = porter;
                            Operation::Uninstall(Box::new(operation))
                        }
                        Draft::Repair(_) => {
                            let mut operation: RepairOperation = from_js_json_value(value)
                                .context("Failed to deserialize repair operation")?;
                            operation.porter = porter;
                            Operation::Repair(Box::new(operation))
                        }
                        Draft::Modify(_) => {
                            let mut operation: ModifyOperation = from_js_json_value(value)
                                .context("Failed to deserialize modify operation")?;
                            operation.porter = porter;
                            Operation::Modify(Box::new(operation))
                        }
                        Draft::Update(_) => {
                            let mut operation: UpdateOperation = from_js_json_value(value)
                                .context("Failed to deserialize update operation")?;
                            operation.porter = porter;
                            Operation::Update(Box::new(operation))
                        }
                    };

                    Ok::<Operation, anyhow::Error>(operation)
                })
            })
            .await?;

            Ok(operation)
        }
    }

    fn from_js_json_value<T: DeserializeOwned>(value: rquickjs::Value<'_>) -> Result<T> {
        let json_value: JsonValue = rquickjs_serde::from_value(value)?;
        serde_json::from_value(json_value).context("Failed to deserialize JSON value")
    }

    #[derive(Debug, Clone, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct InstallDraft {
        pub(crate) porter: Porter,
        pub(crate) entry_input: Option<EntryInput>,
        pub(crate) config_result: Option<ConfigResult>,
    }

    #[derive(Debug, Clone, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct UninstallDraft {
        pub(crate) porter: Porter,
        pub(crate) app_id: String,
        pub(crate) config_result: Option<ConfigResult>,
    }

    #[derive(Debug, Clone, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct RepairDraft {
        pub(crate) porter: Porter,
        pub(crate) app_id: String,
        pub(crate) config_result: Option<ConfigResult>,
    }

    #[derive(Debug, Clone, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct ModifyDraft {
        pub(crate) porter: Porter,
        pub(crate) app_id: String,
        pub(crate) config_result: Option<ConfigResult>,
    }

    #[derive(Debug, Clone, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct UpdateDraft {
        pub(crate) porter: Porter,
        pub(crate) app_id: String,
        pub(crate) config_result: Option<ConfigResult>,
    }
}
