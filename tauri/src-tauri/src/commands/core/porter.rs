use appporter_core::{
    draft::Draft,
    entry::EntryInput,
    operation::Operation,
    porter::{ConfigResult, Metadata, Porter, PorterDatabase},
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
pub(crate) async fn get_porter_config(
    porter: Porter,
    entry_input: EntryInput,
) -> Result<ConfigResult> {
    porter.config(entry_input).await.e()
}

#[command(async)]
#[specta]
pub(crate) async fn plan_porter_operation(draft: Draft) -> Result<Operation> {
    Porter::plan_operation(draft).await.e()
}
