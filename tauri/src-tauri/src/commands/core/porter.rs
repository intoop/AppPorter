use appporter_core::porter::{Metadata, PorterDatabase};

use crate::prelude::*;

#[command(async)]
#[specta]
#[tracing::instrument(err)]
pub(crate) async fn index_porters() -> Result<()> {
    let porter_database = PorterDatabase::global().await?;
    Ok(porter_database.index_porters().await?)
}

#[command(async)]
#[specta]
#[tracing::instrument(err)]
pub(crate) async fn get_all_porter_metadata() -> Result<Vec<Metadata>> {
    let porter_database = PorterDatabase::global().await?;
    Ok(porter_database.get_all_metadata().await?)
}
