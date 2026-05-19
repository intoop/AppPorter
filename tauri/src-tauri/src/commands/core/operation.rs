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
    let tx_total_progress =
        forward_channel_with_name(app_handle.clone(), "operation-total".to_owned()).await?;
    let tx_stage_progress =
        forward_channel_with_name(app_handle.clone(), "operation-stage".to_owned()).await?;
    let tx_task_progress =
        forward_channel_with_name(app_handle, "operation-task".to_owned()).await?;

    operation
        .execute(tx_total_progress, tx_stage_progress, tx_task_progress)
        .await
        .e()
}
