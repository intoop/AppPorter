pub mod portable_apps;

use async_trait::async_trait;
pub use portable_apps::PortableApps;

use crate::{
    prelude::*,
    transaction::{self, Task},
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
pub trait Source {
    fn install(&self) -> InstallOperation;
    fn uninstall(&self) -> RequiredOperation {
        RequiredOperation {
            deriving: true,
            tasks: Vec::new(),
        }
    }
    fn update(&self, _old_source: &(dyn Source + Send + Sync)) -> OptionalOperation {
        OptionalOperation {
            enabled: true,
            deriving: true,
            tasks: Vec::new(),
        }
    }
    fn modify(&self, _old_source: &(dyn Source + Send + Sync)) -> OptionalOperation {
        OptionalOperation {
            enabled: true,
            deriving: true,
            tasks: Vec::new(),
        }
    }
    fn reintegrate(&self) -> OptionalOperation {
        OptionalOperation {
            enabled: true,
            deriving: true,
            tasks: Vec::new(),
        }
    }
    fn repair(&self) -> OptionalOperation {
        OptionalOperation {
            enabled: true,
            deriving: true,
            tasks: Vec::new(),
        }
    }

    async fn execute(
        &self,
        operation_type: OperationType,
        old_source: Option<&(dyn Source + Send + Sync)>,
        tx: OptionalSender<u32>,
    ) -> Result<()> {
        let tasks = match operation_type {
            OperationType::Install => self.install().tasks,
            OperationType::Uninstall => {
                let operation = self.uninstall();
                let mut tasks = operation.tasks;
                if operation.deriving {
                    let mut install_tasks = self.install().tasks;
                    install_tasks.reverse();
                    tasks.extend(
                        install_tasks
                            .into_iter()
                            .map(|task| Task::Inverse(Box::new(task))),
                    );
                }
                tasks
            }
            OperationType::Update => {
                let old_source = old_source.context("Update requires old source")?;
                let operation = self.update(old_source);
                if operation.enabled {
                    let mut tasks = operation.tasks;
                    if operation.deriving {
                        let mut old_install_tasks = old_source.install().tasks;
                        old_install_tasks.reverse();
                        tasks.extend(
                            old_install_tasks
                                .into_iter()
                                .map(|task| Task::Inverse(Box::new(task))),
                        );
                        tasks.extend(self.install().tasks);
                    }
                    tasks
                } else {
                    return Ok(());
                }
            }
            OperationType::Modify => {
                let old_source = old_source.context("Modify requires old source")?;
                let operation = self.modify(old_source);
                if operation.enabled {
                    let mut tasks = operation.tasks;
                    if operation.deriving {
                        let mut old_install_tasks = old_source.install().tasks;
                        old_install_tasks.reverse();
                        tasks.extend(
                            old_install_tasks
                                .into_iter()
                                .map(|task| Task::Inverse(Box::new(task))),
                        );
                        tasks.extend(self.install().tasks);
                    }
                    tasks
                } else {
                    return Ok(());
                }
            }
            OperationType::Reintegrate => {
                let operation = self.reintegrate();
                if operation.enabled {
                    let mut tasks = operation.tasks;
                    if operation.deriving {
                        let mut install_tasks = self.install().tasks;
                        install_tasks.reverse();
                        tasks.extend(
                            install_tasks
                                .into_iter()
                                .map(|task| Task::Inverse(Box::new(task))),
                        );
                        tasks.extend(self.install().tasks);
                    }
                    tasks
                } else {
                    return Ok(());
                }
            }
            OperationType::Repair => {
                let operation = self.repair();
                if operation.enabled {
                    let mut tasks = operation.tasks;
                    if operation.deriving {
                        let mut install_tasks = self.install().tasks;
                        install_tasks.reverse();
                        tasks.extend(
                            install_tasks
                                .into_iter()
                                .map(|task| Task::Inverse(Box::new(task))),
                        );
                        tasks.extend(self.install().tasks);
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
