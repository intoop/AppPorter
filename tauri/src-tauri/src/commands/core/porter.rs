use appporter_core::porter::{Metadata, PorterDatabase};

use crate::prelude::*;

#[command(async)]
#[specta]
#[tracing::instrument(err)]
pub(crate) async fn index_porters() -> Result<()> {
    PorterDatabase::global()
        .await
        .e()?
        .index_porters()
        .await
        .e()
}

#[command(async)]
#[specta]
#[tracing::instrument(err)]
pub(crate) async fn get_all_porter_metadata() -> Result<Vec<Metadata>> {
    PorterDatabase::global()
        .await
        .e()?
        .get_all_metadata()
        .await
        .e()
}
