use std::collections::HashMap;

use appporter_core::{
    porter::{
        PorterProvider as _,
        database::PorterDatabase,
        js::{Config, Entries, EntryInput, Metadata, execute},
    },
    transaction::Transaction,
};
use serde_json::Value;

use crate::prelude::*;

#[command(async)]
#[specta]
pub(crate) async fn porter_install(
    porter_identifier: &str,
    entry_input: EntryInput,
    config_values: HashMap<String, Value>,
) -> Result<()> {
    Transaction::new(
        PorterDatabase::global()
            .await
            .map_cmd_err()?
            .get_porter(porter_identifier)
            .await
            .map_cmd_err()?
            .ok_or_else(|| anyhow::anyhow!("Porter not found: {porter_identifier}"))
            .map_cmd_err()?
            .install(entry_input, config_values)
            .await
            .map_cmd_err()?
            .tasks
            .into_iter()
            .map(Into::into)
            .collect(),
        None.into(),
    )
    .map_cmd_err()?
    .execute()
    .await
    .map_cmd_err()?;

    Ok(())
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
pub(crate) async fn get_porter_entries(porter_identifier: &str) -> Result<Entries> {
    let porter_database = PorterDatabase::global().await.map_cmd_err()?;
    let porter = porter_database
        .get_porter(porter_identifier)
        .await
        .map_cmd_err()?
        .ok_or_else(|| anyhow::anyhow!("Porter not found: {porter_identifier}"))
        .map_cmd_err()?;

    Ok(porter.entries)
}

#[command(async)]
#[specta]
pub(crate) async fn get_porter_config(
    porter_identifier: &str,
    entry_input: EntryInput,
) -> Result<Config> {
    let porter_database = PorterDatabase::global().await.map_cmd_err()?;
    porter_database
        .get_porter(porter_identifier)
        .await
        .map_cmd_err()?
        .ok_or_else(|| anyhow::anyhow!("Porter not found: {porter_identifier}"))
        .map_cmd_err()?;

    execute::config(porter_identifier, entry_input)
        .await
        .map_cmd_err()
}
