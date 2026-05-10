use appporter_core::{
    entry::EntryInput,
    operation::InstallOperation,
    porter::{Config, ConfigValues, Metadata, Porter, PorterDatabase},
};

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
pub(crate) async fn porter_select(porter: Porter, entry_input: EntryInput) -> Result<ConfigValues> {
    porter.select(entry_input).await.e()
}

#[command(async)]
#[specta]
pub(crate) async fn get_porter_config(porter: Porter) -> Result<Config> {
    porter.config().await.e()
}

#[command(async)]
#[specta]
pub(crate) async fn plan_porter_install(porter: Porter) -> Result<InstallOperation> {
    porter.plan_install().await.e()
}
