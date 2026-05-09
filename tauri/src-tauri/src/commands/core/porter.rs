use std::collections::HashMap;

use appporter_core::{
    entry::EntryInput,
    operation::InstallOperation,
    porter::{CURRENT_PORTER, Config, Metadata, Porter, PorterDatabase},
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
pub(crate) async fn set_current_porter(porter_id: String) -> Result<()> {
    let porter = Porter::from_identifier(&porter_id).await.e()?;
    CURRENT_PORTER.set(Some(porter)).e()
}

#[command(async)]
#[specta]
pub(crate) async fn porter_select(entry_input: EntryInput) -> Result<HashMap<String, Value>> {
    let porter = CURRENT_PORTER
        .get()
        .ok_or_else(|| anyhow!("No porter loaded"))
        .e()?;
    let mut porter = porter.lock().await;
    porter.select(entry_input).await.e()
}

#[command(async)]
#[specta]
pub(crate) async fn get_porter_config() -> Result<Config> {
    let porter = CURRENT_PORTER
        .get()
        .ok_or_else(|| anyhow!("No porter loaded"))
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
        .ok_or_else(|| anyhow!("No porter loaded"))
        .e()?;
    let mut porter = porter.lock().await;
    porter.plan_install(config_values).await.e()
}
