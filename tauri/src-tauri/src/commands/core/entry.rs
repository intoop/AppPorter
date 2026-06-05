use appporter_core::{
    entry::{self, EntryInput},
    porter::{Porter, PorterDatabase},
};

use crate::prelude::*;

#[command(async)]
#[specta]
#[tracing::instrument(err, fields(trace_id = next_trace_id()))]
pub(crate) async fn get_entry_input(input: &str) -> CommandResult<Option<EntryInput>> {
    Ok(entry::get_entry_input(input).await)
}

#[command(async)]
#[specta]
#[tracing::instrument(skip(entry_input), err, fields(trace_id = next_trace_id()))]
pub(crate) async fn get_matching_porters(
    entry_input: EntryInput,
) -> CommandResult<Option<Vec<Porter>>> {
    let porter_database = PorterDatabase::global().await?;
    Ok(porter_database.get_matching_porters(&entry_input).await?)
}
