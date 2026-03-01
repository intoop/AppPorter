pub mod get;
pub mod helpers;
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
    pub id: String,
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
    pub file: Option<FileEntry>,
    pub dir: Option<DirEntry>,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub struct FileEntry {
    pub supported_extensions: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Copy)]
#[serde(rename_all = "snake_case")]
pub struct DirEntry {}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
#[serde(tag = "type")]
pub enum EntryInput {
    Archive(ArchiveEntryInput),
    Dir(DirEntryInput),
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub struct ArchiveEntryInput {
    pub relative_path: String,
    pub archive_path: String,
    pub password: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub struct DirEntryInput {
    pub relative_path: String,
    pub absolute_path: String,
    pub dir_path: String,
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
    pub name: Option<String>,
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
    Select(SelectType, Vec<String>),

    ExecutableType,
    Scope,
    Path,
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
        get::plan_install(&self.id, entry_input, config_values).await
    }
    async fn plan_uninstall(&self, app_id: String) -> Result<UninstallOperation> {
        Ok(UninstallOperation {
            app_id,
            deriving: true,
            tasks: get::plan_operation(&self.id, "uninstall").await?,
        })
    }
    async fn plan_update(
        &self,
        app_id: String,
        _old_source: &(dyn PorterProvider + Send + Sync),
    ) -> Result<UpdateOperation> {
        Ok(UpdateOperation {
            app_id,
            enabled: true,
            deriving: true,
            tasks: get::plan_operation(&self.id, "update").await?,
        })
    }
    async fn plan_modify(
        &self,
        app_id: String,
        _old_source: &(dyn PorterProvider + Send + Sync),
    ) -> Result<ModifyOperation> {
        Ok(ModifyOperation {
            app_id,
            enabled: true,
            deriving: true,
            tasks: get::plan_operation(&self.id, "modify").await?,
        })
    }
    async fn plan_reintegrate(&self, app_id: String) -> Result<ReintegrateOperation> {
        Ok(ReintegrateOperation {
            app_id,
            enabled: true,
            deriving: true,
            tasks: get::plan_operation(&self.id, "reintegrate").await?,
        })
    }
    async fn plan_repair(&self, app_id: String) -> Result<RepairOperation> {
        Ok(RepairOperation {
            app_id,
            enabled: true,
            deriving: true,
            tasks: get::plan_operation(&self.id, "repair").await?,
        })
    }
}
