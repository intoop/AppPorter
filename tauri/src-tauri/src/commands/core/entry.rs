use appporter_core::{
    entry::{self, EntryInput},
    porter::{PorterDatabase, PorterDto},
};

use crate::prelude::*;

#[command(async)]
#[specta]
pub(crate) async fn get_entry_input(input: &str) -> Result<Option<EntryInput>> {
    Ok(entry::get_entry_input(input).await)
}

#[command(async)]
#[specta]
pub(crate) async fn get_matching_porters(
    entry_input: EntryInput,
) -> Result<Option<Vec<PorterDto>>> {
    let Ok(porter_database) = PorterDatabase::global().await else {
        return Ok(None);
    };

    Ok(porter_database.get_matching_porters(&entry_input).await)
}
