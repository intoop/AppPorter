use std::collections::HashMap;

use appporter_core::{
    operation::{InstallOperation, Operation},
    porter::{
        PorterProvider as _,
        database::PorterDatabase,
        js::{Config, Entries, EntryInput, JsPorter, Metadata, get},
    },
};
use serde_json::Value;

use crate::prelude::*;

#[command(async)]
#[specta]
pub(crate) async fn execute_operation(app_handle: AppHandle, operation: Operation) -> Result<()> {
    let tx = forward_channel(app_handle).await?;
    operation.execute(tx).await.map_cmd_err()
}

#[command(async)]
#[specta]
pub(crate) async fn plan_porter_install(
    porter_id: &str,
    entry_input: EntryInput,
    config_values: HashMap<String, Value>,
) -> Result<InstallOperation> {
    JsPorter {
        id: porter_id.to_owned(),
    }
    .plan_install(entry_input, config_values)
    .await
    .map_cmd_err()
}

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
    get::entries(porter_id).await.map_cmd_err()
}

#[command(async)]
#[specta]
pub(crate) async fn get_porter_config(porter_id: &str, entry_input: EntryInput) -> Result<Config> {
    get::config(porter_id, entry_input).await.map_cmd_err()
}
