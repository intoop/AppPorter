use appporter_core::{
    entry::{self, EntryInput},
    porter::{Porter, PorterDatabase},
};

use crate::prelude::*;

#[command(async)]
#[specta]
#[tracing::instrument(err)]
pub(crate) async fn get_entry_input(input: &str) -> Result<Option<EntryInput>> {
    Ok(entry::get_entry_input(input).await)
}

#[command(async)]
#[specta]
#[tracing::instrument(skip(entry_input), err)]
pub(crate) async fn get_matching_porters(entry_input: EntryInput) -> Result<Option<Vec<Porter>>> {
    let porter_database = PorterDatabase::global().await.e()?;
    porter_database.get_matching_porters(&entry_input).await.e()
}
