use std::collections::HashMap;

use appporter_core::{
    moderator::EntryInput,
    operation::{InstallOperation, Operation},
    porter::{CURRENT_PORTER, Config, Metadata, PorterDatabase},
};
use serde_json::Value;

use crate::prelude::*;

#[command(async)]
#[specta]
pub(crate) async fn get_all_porter_metadata() -> Result<Vec<Metadata>> {
    PorterDatabase::global()
        .await
        .e()?
        .get_all_metadata()
        .await
        .e()
}

#[command(async)]
#[specta]
pub(crate) async fn porter_select(entry_input: EntryInput) -> Result<HashMap<String, Value>> {
    let porter = CURRENT_PORTER
        .get()
        .ok_or_else(|| anyhow::anyhow!("No porter loaded"))
        .e()?;
    let mut porter = porter.lock().await;
    porter.select(entry_input).await.e()
}

#[command(async)]
#[specta]
pub(crate) async fn get_porter_config() -> Result<Config> {
    let porter = CURRENT_PORTER
        .get()
        .ok_or_else(|| anyhow::anyhow!("No porter loaded"))
        .e()?;
    let mut porter = porter.lock().await;
    porter.config().await.e()
}

#[command(async)]
#[specta]
pub(crate) async fn plan_porter_install(
    config_values: HashMap<String, Value>,
) -> Result<InstallOperation> {
    let porter = CURRENT_PORTER
        .get()
        .ok_or_else(|| anyhow::anyhow!("No porter loaded"))
        .e()?;
    let mut porter = porter.lock().await;
    porter.plan_install(config_values).await.e()
}

#[command(async)]
#[specta]
pub(crate) async fn execute_operation(app_handle: AppHandle, operation: Operation) -> Result<()> {
    let tx = forward_channel(app_handle).await?;
    operation.execute(tx).await.e()
}
