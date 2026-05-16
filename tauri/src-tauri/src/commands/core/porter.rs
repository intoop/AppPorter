use appporter_core::{
    entry::EntryInput,
    operation::InstallOperation,
    porter::{Config, ConfigValues, Metadata, Porter, PorterDatabase, SelectResults},
};

use crate::prelude::*;

#[command(async)]
#[specta]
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
pub(crate) async fn get_porter_config(
    porter: Porter,
    entry_input: EntryInput,
    select_results: SelectResults,
) -> Result<Config> {
    porter.config(entry_input, select_results).await.e()
}

#[command(async)]
#[specta]
pub(crate) async fn plan_porter_install(
    porter: Porter,
    entry_input: EntryInput,
    select_results: SelectResults,
    config_values: ConfigValues,
) -> Result<InstallOperation> {
    porter
        .plan_install(entry_input, select_results, config_values)
        .await
        .e()
}
