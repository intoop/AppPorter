pub mod database;
pub mod js;

use std::collections::HashMap;

use anyhow::Ok;
use async_trait::async_trait;
use serde_json::Value;

use crate::{
    porter::js::EntryInput,
    prelude::*,
    transaction::{
        self, TaskOrInverse, Transaction,
        task::{Inverse, Task, TaskCommit},
    },
};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum Operation {
    Install(InstallOperation),
    Uninstall(UninstallOperation),
    Update(UpdateOperation),
    Modify(ModifyOperation),
    Reintegrate(ReintegrateOperation),
    Repair(RepairOperation),
}

impl From<InstallOperation> for Operation {
    fn from(operation: InstallOperation) -> Self {
        Operation::Install(operation)
    }
}

impl From<UninstallOperation> for Operation {
    fn from(operation: UninstallOperation) -> Self {
        Operation::Uninstall(operation)
    }
}

impl From<UpdateOperation> for Operation {
    fn from(operation: UpdateOperation) -> Self {
        Operation::Update(operation)
    }
}

impl From<ModifyOperation> for Operation {
    fn from(operation: ModifyOperation) -> Self {
        Operation::Modify(operation)
    }
}

impl From<ReintegrateOperation> for Operation {
    fn from(operation: ReintegrateOperation) -> Self {
        Operation::Reintegrate(operation)
    }
}

impl From<RepairOperation> for Operation {
    fn from(operation: RepairOperation) -> Self {
        Operation::Repair(operation)
    }
}

impl Operation {
    async fn execute(&self, tx: OptionalSender<u32>) -> Result<()> {
        let tasks: Vec<TaskOrInverse> = match self {
            Operation::Install(operation) => operation
                .tasks
                .clone()
                .into_iter()
                .map(Into::into)
                .collect(),
            Operation::Uninstall(operation) => {
                let tasks: Vec<TaskOrInverse> = operation
                    .tasks
                    .clone()
                    .into_iter()
                    .map(Into::into)
                    .collect();
                if operation.deriving {
                    let inverse_handles: Vec<Box<dyn TaskCommit<Inverse>>> = todo!();
                    let derived_tasks: Vec<TaskOrInverse> = todo!();
                    derived_tasks.extend(tasks);
                }
                tasks
            }
            Operation::Update(operation) => {
                todo!()
            }
            Operation::Modify(operation) => {
                todo!()
            }
            Operation::Reintegrate(operation) => {
                todo!()
            }
            Operation::Repair(operation) => {
                todo!()
            }
        };

        let mut transaction = Transaction::new(tasks, tx)?;
        transaction.execute().await
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub struct InstallOperation {
    pub tasks: Vec<Task>,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub struct UninstallOperation {
    pub deriving: bool,
    pub tasks: Vec<Task>,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub struct UpdateOperation {
    pub enabled: bool,
    pub deriving: bool,
    pub tasks: Vec<Task>,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub struct ModifyOperation {
    pub enabled: bool,
    pub deriving: bool,
    pub tasks: Vec<Task>,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub struct ReintegrateOperation {
    pub enabled: bool,
    pub deriving: bool,
    pub tasks: Vec<Task>,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub struct RepairOperation {
    pub enabled: bool,
    pub deriving: bool,
    pub tasks: Vec<Task>,
}

#[async_trait]
pub trait PorterProvider {
    async fn plan_install(
        &self,
        entry_input: EntryInput,
        config_values: HashMap<String, Value>,
    ) -> Result<InstallOperation>;
    async fn plan_uninstall(&self) -> Result<UninstallOperation> {
        Ok(UninstallOperation {
            deriving: true,
            tasks: Vec::new(),
        })
    }
    async fn plan_update(
        &self,
        _old_source: &(dyn PorterProvider + Send + Sync),
    ) -> Result<UpdateOperation> {
        Ok(UpdateOperation {
            enabled: true,
            deriving: true,
            tasks: Vec::new(),
        })
    }
    async fn plan_modify(
        &self,
        _old_source: &(dyn PorterProvider + Send + Sync),
    ) -> Result<ModifyOperation> {
        Ok(ModifyOperation {
            enabled: true,
            deriving: true,
            tasks: Vec::new(),
        })
    }
    async fn plan_reintegrate(&self) -> Result<ReintegrateOperation> {
        Ok(ReintegrateOperation {
            enabled: true,
            deriving: true,
            tasks: Vec::new(),
        })
    }
    async fn plan_repair(&self) -> Result<RepairOperation> {
        Ok(RepairOperation {
            enabled: true,
            deriving: true,
            tasks: Vec::new(),
        })
    }
}
