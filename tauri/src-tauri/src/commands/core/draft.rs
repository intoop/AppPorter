use appporter_core::{
    operation::{Operation, draft::Draft},
    plugin::ConfigValue,
};
use tauri::Listener as _;

use crate::prelude::*;

#[command(async)]
#[specta]
#[tracing::instrument(skip(draft), err, fields(trace_id = next_trace_id()))]
pub(crate) async fn draft_config(
    app_handle: AppHandle,
    draft: Draft,
) -> CommandResult<ConfigValue> {
    let (tx, mut rx) =
        tokio::sync::mpsc::channel::<appporter_core::operation::draft::ConfigPageRequest>(1);

    tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            app_handle.once("porter-config-value", move |event| {
                let payload: appporter_core::operation::draft::ConfigValuePayload =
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

            let event_name = "porter-config-page";
            if let Err(err) = app_handle.emit(event_name, msg.payload) {
                tracing::error!(error = %err, event_name = %event_name, "failed to emit event");
            }
        }
    });

    Ok(draft.config(tx).await?)
}

#[command(async)]
#[specta]
#[tracing::instrument(skip(draft), err, fields(trace_id = next_trace_id()))]
pub(crate) async fn plan_operation(draft: Draft) -> CommandResult<Operation> {
    Ok(draft.plan_operation().await?)
}
