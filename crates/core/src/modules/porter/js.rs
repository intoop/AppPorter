pub mod get;
pub mod runtime;
pub mod sdk;

use std::collections::HashMap;

use async_trait::async_trait;
use serde_json::Value;

use crate::{
    porter::{
        InstallOperation, ModifyOperation, PorterProvider, ReintegrateOperation, RepairOperation,
        UninstallOperation, UpdateOperation,
    },
    prelude::*,
};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub struct JsPorter {
    pub metadata: Metadata,
    pub entries: Entries,
    pub config: Option<Config>,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub struct Metadata {
    pub identifier: String,
    pub name: String,
    pub icon: Option<String>,
    pub version: String,
    pub author: String,
    pub description: String,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub struct Entries {
    pub archive: ArchiveEntry,
    pub dir: DirEntry,
    pub executable: ExecutableEntry,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub struct ArchiveEntry {
    pub enable_select: bool,
    pub folder_only: bool,
    pub filter_extensions: Vec<String>,
    pub select_extensions: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub struct DirEntry {
    pub enable_select: bool,
    pub folder_only: bool,
    pub filter_extensions: Vec<String>,
    pub select_extensions: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Copy)]
#[serde(rename_all = "snake_case")]
pub struct ExecutableEntry {}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
#[serde(tag = "type")]
pub enum EntryInput {
    Archive(ArchiveEntryInput),
    Dir(DirEntryInput),
    Executable(ExecutableEntryInput),
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub struct ArchiveEntryInput {
    pub archive_path: String,
    pub password: Option<String>,
    pub selected_path: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub struct DirEntryInput {
    pub path: String,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub struct ExecutableEntryInput {
    pub path: String,
}
#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub struct Config {
    pub all: Vec<Section>,
    pub archive: Vec<Section>,
    pub dir: Vec<Section>,
    pub executable: Vec<Section>,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub struct Section {
    pub name: String,
    pub config: Vec<Input>,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub struct Input {
    pub name: String,
    pub label: String,
    pub r#type: InputType,
    pub default: Option<Value>,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum InputType {
    String,
    Number,
    Bool,
    Path,
    Select(SelectInput),
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum SelectInput {
    Scope,
    Custom(SelectType, Vec<String>),
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Copy)]
#[serde(rename_all = "snake_case")]
pub enum SelectType {
    Single,
    Multiple,
}

#[async_trait]
impl PorterProvider for JsPorter {
    async fn plan_install(
        &self,
        entry_input: EntryInput,
        config_values: HashMap<String, Value>,
    ) -> Result<InstallOperation> {
        let app_id = {
            let timestamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|e| anyhow::anyhow!("Time error: {e}"))?
                .as_millis();
            format!("app-{timestamp}")
        };

        Ok(InstallOperation {
            tasks: get::install_plan(
                &self.metadata.identifier,
                entry_input,
                config_values,
                app_id,
            )
            .await?,
        })
    }
    async fn plan_uninstall(&self) -> Result<UninstallOperation> {
        Ok(UninstallOperation {
            deriving: true,
            tasks: get::operation_plan(&self.metadata.identifier, "uninstall").await?,
        })
    }
    async fn plan_update(
        &self,
        _old_source: &(dyn PorterProvider + Send + Sync),
    ) -> Result<UpdateOperation> {
        Ok(UpdateOperation {
            enabled: true,
            deriving: true,
            tasks: get::operation_plan(&self.metadata.identifier, "update").await?,
        })
    }
    async fn plan_modify(
        &self,
        _old_source: &(dyn PorterProvider + Send + Sync),
    ) -> Result<ModifyOperation> {
        Ok(ModifyOperation {
            enabled: true,
            deriving: true,
            tasks: get::operation_plan(&self.metadata.identifier, "modify").await?,
        })
    }
    async fn plan_reintegrate(&self) -> Result<ReintegrateOperation> {
        Ok(ReintegrateOperation {
            enabled: true,
            deriving: true,
            tasks: get::operation_plan(&self.metadata.identifier, "reintegrate").await?,
        })
    }
    async fn plan_repair(&self) -> Result<RepairOperation> {
        Ok(RepairOperation {
            enabled: true,
            deriving: true,
            tasks: get::operation_plan(&self.metadata.identifier, "repair").await?,
        })
    }
}
