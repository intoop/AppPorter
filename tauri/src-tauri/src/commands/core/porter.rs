use appporter_core::plugin::porter::{Database, Manifest};

use crate::prelude::*;

#[command(async)]
#[specta]
#[tracing::instrument(err, fields(trace_id = next_trace_id()))]
pub(crate) async fn index_porters() -> CommandResult<()> {
    let database = Database::global().await?;
    Ok(database.index_porters().await?)
}

#[command(async)]
#[specta]
#[tracing::instrument(err, fields(trace_id = next_trace_id()))]
pub(crate) async fn get_all_porter_manifests() -> CommandResult<Vec<Manifest>> {
    let database = Database::global().await?;
    Ok(database.get_all_manifests().await?)
}
