use crate::prelude::*;
use appporter_core::{
    input::InputValue,
    operation::{Operation, Type},
    plugin::Porter,
};
use tauri::Listener as _;

#[command(async)]
#[specta]
#[tracing::instrument(skip(porter,operation_type,input_value,instance_id), err, fields(trace_id = next_trace_id()))]
pub(crate) async fn plan_operation(
    porter: Porter,
    operation_type: Type,
    input_value: Option<InputValue>,
    instance_id: String,
    app_handle: AppHandle,
) -> CommandResult<Operation> {
    let (tx, mut rx) = tokio::sync::mpsc::channel::<appporter_core::config::ConfigPageRequest>(1);

    let event_name = "plugin-config-page";
    tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            app_handle.once(event_name, move |event| {
                let payload: appporter_core::config::ConfigValuePayload =
                    match serde_json::from_str(event.payload()) {
                        Ok(value) => value,
                        Err(err) => {
                            tracing::error!(error = %err, "failed to parse porter config value");
                            return;
                        }
                    };

                if payload.id != msg.payload.id {
                    tracing::error!("failed to match config id");
                    return;
                }

                if msg.response.send(payload.config_value).is_err() {
                    tracing::error!("failed to send porter config value");
                }
            });

            if let Err(err) = app_handle.emit(event_name, msg.payload) {
                tracing::error!(error = %err, event_name = %event_name, "failed to emit event");
            }
        }
    });

    Ok(appporter_core::operation::declare(
        porter,
        operation_type,
        input_value,
        &uuid::Uuid::try_parse(&instance_id).map_err(appporter_core::error::Error::from)?,
        tx,
    )
    .await?)
}

#[command(async)]
#[specta]
#[tracing::instrument(skip(app_handle, operation), err, fields(trace_id = next_trace_id()))]
pub(crate) async fn execute_operation(
    app_handle: AppHandle,
    operation: Operation,
) -> CommandResult<()> {
    let tx_total_progress =
        channel::watch::forward_with_name(app_handle.clone(), "operation-total".to_owned());
    let tx_stage_progress =
        channel::watch::forward_with_name(app_handle.clone(), "operation-stage".to_owned());
    let tx_task_progress =
        channel::watch::forward_with_name(app_handle, "operation-task".to_owned());

    operation
        .execute(tx_total_progress, tx_stage_progress, tx_task_progress)
        .await?;
    Ok(())
}
