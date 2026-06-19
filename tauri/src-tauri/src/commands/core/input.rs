use appporter_core::{
    input::{self, InputValue},
    porter::{Porter, PorterDatabase},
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
    let porter_database = PorterDatabase::global().await?;
    Ok(porter_database.get_matching_porters(&input_value).await?)
}
