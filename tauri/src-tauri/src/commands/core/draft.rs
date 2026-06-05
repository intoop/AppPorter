use appporter_core::{draft::Draft, operation::Operation, porter::ConfigState};

use crate::prelude::*;

#[command(async)]
#[specta]
#[tracing::instrument(skip(draft), err)]
pub(crate) async fn draft_config(draft: Draft) -> Result<ConfigState> {
    Ok(draft.config().await?)
}

#[command(async)]
#[specta]
#[tracing::instrument(skip(draft), err)]
pub(crate) async fn plan_operation(draft: Draft) -> Result<Operation> {
    Ok(draft.plan_operation().await?)
}
