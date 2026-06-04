use appporter_core::{draft::Draft, operation::Operation, porter::ConfigState};

use crate::prelude::*;

#[command(async)]
#[specta]
#[tracing::instrument(skip(draft), err)]
pub(crate) async fn draft_config(draft: Draft) -> Result<ConfigState> {
    draft.config().await.e()
}

#[command(async)]
#[specta]
#[tracing::instrument(skip(draft), err)]
pub(crate) async fn plan_operation(draft: Draft) -> Result<Operation> {
    draft.plan_operation().await.e()
}
