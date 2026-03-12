pub mod get;
mod helpers;
mod runtime;
#[cfg(test)]
mod sdk;

use std::collections::HashMap;

use async_trait::async_trait;
use serde_json::Value;
use utils::compile::to_js;

use crate::{
    moderator::{Entries, EntryInput},
    operation::{
        InstallOperation, ModifyOperation, ReintegrateOperation, RepairOperation,
        UninstallOperation, UpdateOperation,
    },
    porter::{Config, Porter},
    prelude::*,
};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(crate) struct JsPorter {
    id: String,
    script: String,
}

#[async_trait]
impl Porter for JsPorter {
    async fn get_from_id(id: &str) -> Result<Self> {
        let porter_path = std::env::current_exe()
            .context("Failed to get current executable path")?
            .parent()
            .ok_or_else(|| anyhow!("Failed to get parent directory of current executable"))?
            .join("porters")
            .join(format!("{id}.ts"));
        let source = tokio::fs::read_to_string(&porter_path)
            .await
            .with_context(|| format!("Failed to read porter script: {}", porter_path.display()))?;
        let script = to_js(&source).with_context(|| {
            format!(
                "Failed to compile porter script to JS: {}",
                porter_path.display()
            )
        })?;

        Ok(Self {
            id: id.to_owned(),
            script,
        })
    }

    fn id(&self) -> &str {
        &self.id
    }

    fn script(&self) -> &str {
        &self.script
    }

    async fn select(&self, entry_input: EntryInput) -> Result<HashMap<String, Value>> {
        get::select(self, entry_input).await
    }

    async fn config(
        &self,
        entry_input: EntryInput,
        select_results: HashMap<String, Value>,
    ) -> Result<Config> {
        get::config(&self, entry_input, select_results).await
    }

    async fn plan_install(
        &self,
        entry_input: EntryInput,
        config_values: HashMap<String, Value>,
    ) -> Result<InstallOperation> {
        let select_results = get::select(self, entry_input.clone()).await?;
        get::plan_install(self, entry_input, select_results, config_values).await
    }

    async fn plan_uninstall(&self, app_id: String) -> Result<UninstallOperation> {
        Ok(UninstallOperation {
            app_id,
            deriving: true,
            tasks: get::plan_operation(&self, "uninstall").await?,
        })
    }

    async fn plan_update(&self, app_id: String) -> Result<UpdateOperation> {
        Ok(UpdateOperation {
            app_id,
            enabled: true,
            deriving: true,
            tasks: get::plan_operation(&self, "update").await?,
        })
    }

    async fn plan_modify(&self, app_id: String) -> Result<ModifyOperation> {
        Ok(ModifyOperation {
            app_id,
            enabled: true,
            deriving: true,
            tasks: get::plan_operation(&self, "modify").await?,
        })
    }

    async fn plan_reintegrate(&self, app_id: String) -> Result<ReintegrateOperation> {
        Ok(ReintegrateOperation {
            app_id,
            enabled: true,
            deriving: true,
            tasks: get::plan_operation(&self, "reintegrate").await?,
        })
    }

    async fn plan_repair(&self, app_id: String) -> Result<RepairOperation> {
        Ok(RepairOperation {
            app_id,
            enabled: true,
            deriving: true,
            tasks: get::plan_operation(&self, "repair").await?,
        })
    }
}
