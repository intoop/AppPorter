use appporter_core::{
    input::{self, InputValue},
    plugin::porter::{Database, Porter},
};

use crate::prelude::*;

#[command(async)]
#[specta]
#[tracing::instrument(err, fields(trace_id = next_trace_id()))]
pub(crate) async fn get_input_value(input: &str) -> CommandResult<Option<InputValue>> {
    Ok(input::get_input_value(input).await)
}

#[command(async)]
#[specta]
#[tracing::instrument(skip(input_value), err, fields(trace_id = next_trace_id()))]
pub(crate) async fn get_matching_porters(
    input_value: InputValue,
) -> CommandResult<Option<Vec<Porter>>> {
    let database = Database::global().await?;
    Ok(database.get_matching_porters(&input_value).await?)
}
