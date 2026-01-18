use appporter_core::porter::{PorterProvider as _, database::PorterDatabase, js::Metadata};

use crate::prelude::*;

#[command(async)]
#[specta]
pub(crate) async fn porter_install(porter_name: &str) -> Result<()> {
    let porter_database = PorterDatabase::global().await.map_cmd_err()?;
    let porter = porter_database
        .get_porter(porter_name)
        .await
        .map_cmd_err()?
        .ok_or_else(|| anyhow::anyhow!("Porter not found: {porter_name}"))
        .map_cmd_err()?;

    porter.install().await.map_cmd_err()?;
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
