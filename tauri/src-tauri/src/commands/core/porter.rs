use std::collections::HashMap;

use appporter_core::{
    moderator::{Entries, EntryInput},
    operation::{InstallOperation, Operation},
    porter::{Metadata, PorterDatabase, get},
};
use serde_json::Value;

use crate::prelude::*;

#[command(async)]
#[specta]
pub(crate) async fn get_all_porter_metadata() -> Result<Vec<Metadata>> {
    PorterDatabase::global()
        .await
        .map_cmd_err()?
        .get_all_metadata()
        .await
        .map_cmd_err()
}

#[command(async)]
#[specta]
pub(crate) async fn get_porter_entries(porter_id: &str) -> Result<Entries> {
    let porter = JsPorter::get_from_id(porter_id).await.map_cmd_err()?;
    get::entries(&porter).await.map_cmd_err()
}

#[command(async)]
#[specta]
pub(crate) async fn get_porter_select(
    porter_id: &str,
    entry_input: EntryInput,
) -> Result<HashMap<String, Value>> {
    let porter = JsPorter::get_from_id(porter_id).await.map_cmd_err()?;
    get::select(&porter, entry_input).await.map_cmd_err()
}

#[command(async)]
#[specta]
pub(crate) async fn get_porter_config(
    porter_id: &str,
    entry_input: EntryInput,
    select_results: HashMap<String, Value>,
) -> Result<Config> {
    let porter = JsPorter::get_from_id(porter_id).await.map_cmd_err()?;
    get::config(&porter, entry_input, select_results)
        .await
        .map_cmd_err()
}

#[command(async)]
#[specta]
pub(crate) async fn plan_porter_install(
    porter_id: &str,
    entry_input: EntryInput,
    select_results: HashMap<String, Value>,
    config_values: HashMap<String, Value>,
) -> Result<InstallOperation> {
    let porter = get_from_id(porter_id).await.map_cmd_err()?;

    let mut operation = get::plan_install(&porter, entry_input, select_results, config_values)
        .await
        .map_cmd_err()?;

    let metadata = get::metadata(&porter).await.map_cmd_err()?;
    let entries = get::entries(&porter).await.map_cmd_err()?;

    operation.new_app.porter_id = metadata.identifier;
    operation.new_app.porter_version = metadata.version;
    operation.new_app.porter_entries = entries;

    Ok(operation)
}

#[command(async)]
#[specta]
pub(crate) async fn execute_operation(app_handle: AppHandle, operation: Operation) -> Result<()> {
    let tx = forward_channel(app_handle).await?;
    operation.execute(tx).await.map_cmd_err()
}
