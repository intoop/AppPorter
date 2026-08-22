//use crate::prelude::*;
//use appporter_core::operation::Operation;
//
//#[command(async)]
//#[specta]
//#[tracing::instrument(skip(app_handle, operation), err, fields(trace_id = next_trace_id()))]
//pub(crate) async fn execute_operation(
//    app_handle: AppHandle,
//    operation: Operation,
//) -> CommandResult<()> {
//    let tx_total_progress =
//        channel::watch::forward_with_name(app_handle.clone(), "operation-total".to_owned());
//    let tx_stage_progress =
//        channel::watch::forward_with_name(app_handle.clone(), "operation-stage".to_owned());
//    let tx_task_progress =
//        channel::watch::forward_with_name(app_handle, "operation-task".to_owned());
//
//    operation
//        .execute(tx_total_progress, tx_stage_progress, tx_task_progress)
//        .await?;
//    Ok(())
//}
