use std::sync::Mutex;

use appporter_core::{draft::Draft, operation::Operation, porter::ConfigValue};
use tauri::Listener as _;

use crate::prelude::*;

#[command(async)]
#[specta]
#[tracing::instrument(skip(draft), err, fields(trace_id = next_trace_id()))]
pub(crate) async fn draft_config(
    app_handle: AppHandle,
    draft: Draft,
) -> CommandResult<ConfigValue> {
    let (tx, mut rx) = tokio::sync::mpsc::channel::<appporter_core::draft::ConfigPageRequest>(1);

    tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            let event_name = "porter-config-page";
            if let Err(err) = app_handle.emit(event_name, msg.payload) {
                tracing::error!(error = %err, event_name = %event_name, "failed to emit event");
            }

            let response = Mutex::new(Some(msg.response));

            app_handle.listen("porter-config-value", move |event| {
                let value = match serde_json::from_str(event.payload()) {
                    Ok(value) => value,
                    Err(err) => {
                        tracing::error!(error = %err, "failed to parse porter config value");
                        return;
                    }
                };

                let response = match response.lock() {
                    Ok(mut response) => response.take(),
                    Err(err) => {
                        tracing::error!(error = %err, "failed to lock porter config response");
                        return;
                    }
                };

                if let Some(response) = response
                    && response.send(ConfigValue(value)).is_err()
                {
                    tracing::error!("failed to send porter config value");
                }
            });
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
