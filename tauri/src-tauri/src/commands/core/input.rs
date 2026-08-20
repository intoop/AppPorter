use crate::prelude::*;
use appporter_core::input::{self, Input};

#[command(async)]
#[specta]
#[tracing::instrument(err, fields(trace_id = next_trace_id()))]
pub(crate) async fn get_input_value(input: &str) -> CommandResult<Option<Input>> {
    Ok(input::get_input_value(input).await)
}
