pub mod database;
pub mod js;

use std::collections::HashMap;

use async_trait::async_trait;
use serde_json::Value;

use crate::{porter::js::EntryInput, prelude::*, transaction::task::Task};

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
    async fn install(
        &self,
        entry_input: EntryInput,
        config_values: HashMap<String, Value>,
    ) -> Result<InstallOperation>;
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
}
