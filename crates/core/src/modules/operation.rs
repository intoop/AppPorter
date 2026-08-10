pub(crate) mod task;
pub(crate) mod transaction;

use crate::{
    config::{ConfigPageRequest, config_page_bridge},
    input::InputValue,
    instance::{Instance, InstanceDatabase, SimpleInstance},
    operation::{
        task::TaskList,
        transaction::{
            PlannedTransaction,
            progress::{StageProgress, TaskProgress, TotalProgress},
        },
    },
    plugin::{
        Plugin as _, Porter,
        runtime::{JsCtxExt as _, with_runtime},
    },
    prelude::*,
};
use rquickjs::function::This;
use tokio::sync::{mpsc, watch};

#[tracing::instrument(skip(tx_config_page), err)]
pub async fn declare(
    porter: Porter,
    operation_type: Type,
    input_value: Option<InputValue>,
    instance_id: &Uuid,
    tx_config_page: mpsc::Sender<ConfigPageRequest>,
) -> Result<Operation> {
    let instance_id = instance_id.to_owned();

    let result = with_runtime(|ctx| {
        Box::pin(async move {
            config_page_bridge(&ctx, tx_config_page)?;
            Porter::load_api(ctx.clone()).await?;

            let ns = Porter::load_module(ctx.clone(), porter.script.clone()).await?;
            let porter_def: rquickjs::Object = ctx.e(ns.get("default"))?;
            let operation: rquickjs::Object = ctx.e(porter_def.get(operation_type.name()))?;
            let plan_fn: rquickjs::Function = ctx.e(operation.get("declare"))?;

            let tasks: Vec<TaskList> = Vec::new();
            let args = serde_json::json!({
                "inputValue": input_value,
                "instanceId": instance_id,
                "tasks": tasks,
            });
            let args = rquickjs_serde::to_value(ctx.clone(), args)?;

            let fn_promise: rquickjs::Promise = ctx.e(plan_fn.call((This(operation), args)))?;
            let value = ctx.e(fn_promise.into_future().await)?;

            let output: (Option<SimpleInstance>, Vec<TaskList>) =
                rquickjs_serde::from_value(value)?;

            let simple_instance = match operation_type {
                Type::Install => {
                    SimpleInstanceType::Install(output.0.ok_code(Error::MissingInstanceDefination)?)
                }
                Type::Uninstall => SimpleInstanceType::Uninstall,
                Type::Repair | Type::Modify | Type::Update => SimpleInstanceType::Repair(output.0),
            };

            let result = Operation {
                simple_instance,
                porter,
                instance_id,
                tasks: output.1,
            };

            Ok::<Operation, Error>(result)
        })
    })
    .await?;

    Ok(result)
}

#[derive(Debug, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Operation {
    pub(crate) simple_instance: SimpleInstanceType,
    pub(crate) porter: Porter,
    pub(crate) instance_id: Uuid,
    pub(crate) tasks: Vec<TaskList>,
}

#[derive(Debug, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum SimpleInstanceType {
    Install(SimpleInstance),
    Uninstall,
    Repair(Option<SimpleInstance>),
    Modify(Option<SimpleInstance>),
    Update(Option<SimpleInstance>),
}

impl Operation {
    #[tracing::instrument(skip(tx_total_progress, tx_stage_progress, tx_task_progress), err)]
    pub async fn execute(
        self,
        tx_total_progress: watch::Sender<TotalProgress>,
        tx_stage_progress: watch::Sender<StageProgress>,
        tx_task_progress: watch::Sender<TaskProgress>,
    ) -> Result<()> {
        let tasks: Vec<TaskList> = match self.simple_instance {
            SimpleInstanceType::Install(simple_instance) => {
                let instance = Instance::from(
                    self.instance_id,
                    simple_instance,
                    self.porter.manifest.identifier,
                    self.porter.manifest.version,
                );
                InstanceDatabase::global().await?.upsert(&instance).await?;
                self.tasks
            }
            SimpleInstanceType::Uninstall => {
                InstanceDatabase::global()
                    .await?
                    .remove(self.instance_id)
                    .await?;
                self.tasks
            }
            SimpleInstanceType::Repair(simple_instance)
            | SimpleInstanceType::Modify(simple_instance)
            | SimpleInstanceType::Update(simple_instance) => {
                if let Some(simple_instance) = simple_instance {
                    InstanceDatabase::global()
                        .await?
                        .apply_simple_instance(self.instance_id, simple_instance)
                        .await?;
                }
                self.tasks
            }
        };

        let transaction = PlannedTransaction::new(
            tasks,
            tx_total_progress,
            tx_stage_progress,
            tx_task_progress,
        );
        transaction.prepare().await?.execute().await?;

        Ok(())
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum Type {
    Install,
    Uninstall,
    Repair,
    Modify,
    Update,
}

impl Type {
    fn name(self) -> &'static str {
        match self {
            Self::Install => "install",
            Self::Uninstall => "uninstall",
            Self::Repair => "repair",
            Self::Modify => "modify",
            Self::Update => "update",
        }
    }
}
