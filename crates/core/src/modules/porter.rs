pub mod database;
pub mod js;

use std::collections::HashMap;

use anyhow::Ok;
use async_trait::async_trait;
use serde_json::Value;

use crate::{
    operation::{
        InstallOperation, ModifyOperation, ReintegrateOperation, RepairOperation,
        UninstallOperation, UpdateOperation,
    },
    porter::js::EntryInput,
    prelude::*,
};

#[async_trait]
pub trait PorterProvider {
    async fn plan_install(
        &self,
        entry_input: EntryInput,
        config_values: HashMap<String, Value>,
    ) -> Result<InstallOperation>;
    async fn plan_uninstall(&self, app_id: String) -> Result<UninstallOperation> {
        Ok(UninstallOperation {
            app_id,
            deriving: true,
            tasks: Vec::new(),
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
            tasks: Vec::new(),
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
            tasks: Vec::new(),
        })
    }
    async fn plan_reintegrate(&self, app_id: String) -> Result<ReintegrateOperation> {
        Ok(ReintegrateOperation {
            app_id,
            enabled: true,
            deriving: true,
            tasks: Vec::new(),
        })
    }
    async fn plan_repair(&self, app_id: String) -> Result<RepairOperation> {
        Ok(RepairOperation {
            app_id,
            enabled: true,
            deriving: true,
            tasks: Vec::new(),
        })
    }
}
