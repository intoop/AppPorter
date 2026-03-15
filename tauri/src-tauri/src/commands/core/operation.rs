use appporter_core::operation::Operation;

use crate::prelude::*;

#[command(async)]
#[specta]
pub(crate) async fn execute_operation(app_handle: AppHandle, operation: Operation) -> Result<()> {
    let tx = forward_channel(app_handle).await?;
    operation.execute(tx).await.e()
}
