use appporter_core::porter::{Manifest, PorterDatabase};

use crate::prelude::*;

#[command(async)]
#[specta]
#[tracing::instrument(err, fields(trace_id = next_trace_id()))]
pub(crate) async fn index_porters() -> CommandResult<()> {
    let porter_database = PorterDatabase::global().await?;
    Ok(porter_database.index_porters().await?)
}

#[command(async)]
#[specta]
#[tracing::instrument(err, fields(trace_id = next_trace_id()))]
pub(crate) async fn get_all_porter_manifests() -> CommandResult<Vec<Manifest>> {
    let porter_database = PorterDatabase::global().await?;
    Ok(porter_database.get_all_manifests().await?)
}
