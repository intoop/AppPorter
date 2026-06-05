use appporter_core::{draft::Draft, operation::Operation, porter::ConfigState};

use crate::prelude::*;

#[command(async)]
#[specta]
#[tracing::instrument(skip(draft), err, fields(trace_id = next_trace_id()))]
pub(crate) async fn draft_config(draft: Draft) -> CommandResult<ConfigState> {
    Ok(draft.config().await?)
}

#[command(async)]
#[specta]
#[tracing::instrument(skip(draft), err, fields(trace_id = next_trace_id()))]
pub(crate) async fn plan_operation(draft: Draft) -> CommandResult<Operation> {
    Ok(draft.plan_operation().await?)
}
