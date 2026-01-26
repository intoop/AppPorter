pub mod database;
pub mod js;

use async_trait::async_trait;

use crate::{
    prelude::*,
    transaction::{self, TaskOrInverse, inverse_task::InverseTask, task::Task},
};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Copy)]
#[serde(rename_all = "snake_case")]
pub enum OperationType {
    Install,
    Uninstall,
    Update,
    Modify,
    Reintegrate,
    Repair,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub struct InstallOperation {
    pub tasks: Vec<Task>,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub struct RequiredOperation {
    pub deriving: bool,
    pub tasks: Vec<Task>,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub struct OptionalOperation {
    pub enabled: bool,
    pub deriving: bool,
    pub tasks: Vec<Task>,
}

#[async_trait]
pub trait PorterProvider {
    async fn install(&self) -> Result<InstallOperation>;
    async fn uninstall(&self) -> Result<RequiredOperation> {
        Ok(RequiredOperation {
            deriving: true,
            tasks: Vec::new(),
        })
    }
    async fn update(
        &self,
        _old_source: &(dyn PorterProvider + Send + Sync),
    ) -> Result<OptionalOperation> {
        Ok(OptionalOperation {
            enabled: true,
            deriving: true,
            tasks: Vec::new(),
        })
    }
    async fn modify(
        &self,
        _old_source: &(dyn PorterProvider + Send + Sync),
    ) -> Result<OptionalOperation> {
        Ok(OptionalOperation {
            enabled: true,
            deriving: true,
            tasks: Vec::new(),
        })
    }
    async fn reintegrate(&self) -> Result<OptionalOperation> {
        Ok(OptionalOperation {
            enabled: true,
            deriving: true,
            tasks: Vec::new(),
        })
    }
    async fn repair(&self) -> Result<OptionalOperation> {
        Ok(OptionalOperation {
            enabled: true,
            deriving: true,
            tasks: Vec::new(),
        })
    }

    async fn execute(
        &self,
        operation_type: OperationType,
        old_source: Option<&(dyn PorterProvider + Send + Sync)>,
        tx: OptionalSender<u32>,
    ) -> Result<()> {
        let tasks: Vec<TaskOrInverse> = match operation_type {
            OperationType::Install => self
                .install()
                .await?
                .tasks
                .into_iter()
                .map(Into::into)
                .collect(),
            OperationType::Uninstall => {
                let operation = self.uninstall().await?;
                let mut tasks: Vec<TaskOrInverse> =
                    operation.tasks.into_iter().map(Into::into).collect();
                if operation.deriving {
                    let mut install_tasks = self.install().await?.tasks;
                    install_tasks.reverse();
                    tasks.extend(
                        install_tasks
                            .into_iter()
                            .map(|task| TaskOrInverse::Inverse(InverseTask::new(task))),
                    );
                }
                tasks
            }
            OperationType::Update => {
                let old_source = old_source.context("Update requires old source")?;
                let operation = self.update(old_source).await?;
                if operation.enabled {
                    let mut tasks: Vec<TaskOrInverse> =
                        operation.tasks.into_iter().map(Into::into).collect();
                    if operation.deriving {
                        let mut old_install_tasks = old_source.install().await?.tasks;
                        old_install_tasks.reverse();
                        tasks.extend(
                            old_install_tasks
                                .into_iter()
                                .map(|task| TaskOrInverse::Inverse(InverseTask::new(task))),
                        );
                        tasks.extend(self.install().await?.tasks.into_iter().map(Into::into));
                    }
                    tasks
                } else {
                    return Ok(());
                }
            }
            OperationType::Modify => {
                let old_source = old_source.context("Modify requires old source")?;
                let operation = self.modify(old_source).await?;
                if operation.enabled {
                    let mut tasks: Vec<TaskOrInverse> =
                        operation.tasks.into_iter().map(Into::into).collect();
                    if operation.deriving {
                        let mut old_install_tasks = old_source.install().await?.tasks;
                        old_install_tasks.reverse();
                        tasks.extend(
                            old_install_tasks
                                .into_iter()
                                .map(|task| TaskOrInverse::Inverse(InverseTask::new(task))),
                        );
                        tasks.extend(self.install().await?.tasks.into_iter().map(Into::into));
                    }
                    tasks
                } else {
                    return Ok(());
                }
            }
            OperationType::Reintegrate => {
                let operation = self.reintegrate().await?;
                if operation.enabled {
                    let mut tasks: Vec<TaskOrInverse> =
                        operation.tasks.into_iter().map(Into::into).collect();
                    if operation.deriving {
                        let mut install_tasks = self.install().await?.tasks;
                        install_tasks.reverse();
                        tasks.extend(
                            install_tasks
                                .into_iter()
                                .map(|task| TaskOrInverse::Inverse(InverseTask::new(task))),
                        );
                        tasks.extend(self.install().await?.tasks.into_iter().map(Into::into));
                    }
                    tasks
                } else {
                    return Ok(());
                }
            }
            OperationType::Repair => {
                let operation = self.repair().await?;
                if operation.enabled {
                    let mut tasks: Vec<TaskOrInverse> =
                        operation.tasks.into_iter().map(Into::into).collect();
                    if operation.deriving {
                        let mut install_tasks = self.install().await?.tasks;
                        install_tasks.reverse();
                        tasks.extend(
                            install_tasks
                                .into_iter()
                                .map(|task| TaskOrInverse::Inverse(InverseTask::new(task))),
                        );
                        tasks.extend(self.install().await?.tasks.into_iter().map(Into::into));
                    }
                    tasks
                } else {
                    return Ok(());
                }
            }
        };

        let mut transaction = transaction::Transaction::new(tasks, tx)?;
        transaction.execute().await
    }
}
