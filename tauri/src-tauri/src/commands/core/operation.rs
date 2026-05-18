use appporter_core::{
    operation::{Draft, Operation},
    porter::ConfigState,
};

use crate::prelude::*;

#[command(async)]
#[specta]
pub(crate) async fn draft_config(draft: Draft) -> Result<ConfigState> {
    draft.config().await.e()
}

#[command(async)]
#[specta]
pub(crate) async fn plan_operation(draft: Draft) -> Result<Operation> {
    draft.plan_operation().await.e()
}

#[command(async)]
#[specta]
pub(crate) async fn execute_operation(app_handle: AppHandle, operation: Operation) -> Result<()> {
    let tx = forward_channel(app_handle).await?;
    operation.execute(tx).await.e()
}
