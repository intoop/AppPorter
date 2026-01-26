use std::collections::HashMap;

use appporter_core::{
    library::app::App,
    porter::{
        PorterProvider as _,
        database::PorterDatabase,
        js::{Config, Entries, EntryInput, Metadata, runtime},
    },
    transaction::{self, TaskOrInverse},
};
use serde_json::Value as JsonValue;

use crate::prelude::*;

#[command(async)]
#[specta]
pub(crate) async fn porter_install(porter_identifier: &str) -> Result<()> {
    let porter_database = PorterDatabase::global().await.map_cmd_err()?;
    let porter = porter_database
        .get_porter(porter_identifier)
        .await
        .map_cmd_err()?
        .ok_or_else(|| anyhow::anyhow!("Porter not found: {porter_identifier}"))
        .map_cmd_err()?;

    porter.install().await.map_cmd_err()?;
    Ok(())
}

#[command(async)]
#[specta]
pub(crate) async fn porter_install_with_config(
    porter_identifier: &str,
    entry_input: EntryInput,
    config_values: HashMap<String, JsonValue>,
    app_handle: AppHandle,
) -> Result<App> {
    let (tx, mut rx) = tokio::sync::mpsc::channel(100);

    let app_handle_clone = app_handle.clone();
    tokio::spawn(async move {
        while let Some(progress) = rx.recv().await {
            let _ = app_handle_clone.emit("install_progress", progress);
        }
    });

    let app_id = {
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| anyhow::anyhow!("Time error: {e}"))
            .map_cmd_err()?
            .as_millis();
        format!("app-{timestamp}")
    };

    let tasks = runtime::execute_install(
        porter_identifier,
        entry_input,
        config_values,
        app_id.clone(),
    )
    .await
    .map_cmd_err()?;

    let task_or_inverses: Vec<TaskOrInverse> = tasks.into_iter().map(Into::into).collect();
    let mut transaction =
        transaction::Transaction::new(task_or_inverses, OptionalSender(Some(tx.clone())))
            .map_cmd_err()?;

    transaction.execute().await.map_cmd_err()?;

    let _ = tx.send(101).await;

    let mut app = App::new().await.map_cmd_err()?;
    app.id = app_id;
    app.name = "Installed Application".to_string();

    Ok(app)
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

    runtime::execute_config(porter_identifier, entry_input)
        .await
        .map_cmd_err()
}
