mod portable_apps;

use crate::{
    prelude::*,
    transaction::{self, Task},
};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(crate) enum OperationType {
    Install,
    Uninstall,
    Update,
    Modify,
    Reintegrate,
    Repair,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(crate) struct InstallOperation {
    tasks: Vec<Task>,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(crate) struct RequiredOperation {
    deriving: bool,
    tasks: Vec<Task>,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(crate) struct OptionalOperation {
    enabled: bool,
    deriving: bool,
    tasks: Vec<Task>,
}

pub(crate) trait Source {
    fn install(&self) -> InstallOperation;
    fn uninstall(&self) -> RequiredOperation {
        RequiredOperation {
            deriving: true,
            tasks: Vec::new(),
        }
    }
    fn update(&self) -> OptionalOperation {
        OptionalOperation {
            enabled: false,
            deriving: true,
            tasks: Vec::new(),
        }
    }
    fn modify(&self) -> OptionalOperation {
        OptionalOperation {
            enabled: false,
            deriving: true,
            tasks: Vec::new(),
        }
    }
    fn reintegrate(&self) -> OptionalOperation {
        OptionalOperation {
            enabled: false,
            deriving: true,
            tasks: Vec::new(),
        }
    }
    fn repair(&self) -> OptionalOperation {
        OptionalOperation {
            enabled: false,
            deriving: true,
            tasks: Vec::new(),
        }
    }

    fn execute(&self, operation_type: OperationType) {
        let tasks = match operation_type {
            OperationType::Install => self.install().tasks,
            OperationType::Uninstall => {
                let operation = self.uninstall();
                let tasks = operation.tasks;
                if operation.deriving {}
                tasks
            }
            OperationType::Update => {
                let operation = self.update();
                if operation.enabled {
                    let tasks = operation.tasks;
                    if operation.deriving {}
                    tasks
                } else {
                    return;
                }
            }
            OperationType::Modify => {
                let operation = self.modify();
                if operation.enabled {
                    let tasks = operation.tasks;
                    if operation.deriving {}
                    tasks
                } else {
                    return;
                }
            }
            OperationType::Reintegrate => {
                let operation = self.reintegrate();
                if operation.enabled {
                    let tasks = operation.tasks;
                    if operation.deriving {}
                    tasks
                } else {
                    return;
                }
            }
            OperationType::Repair => {
                let operation = self.repair();
                if operation.enabled {
                    let tasks = operation.tasks;
                    if operation.deriving {}
                    tasks
                } else {
                    return;
                }
            }
        };

        transaction::Transaction::new(tasks, None.into());
    }
}
