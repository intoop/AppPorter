#![allow(clippy::needless_pass_by_value)]
pub(crate) mod core;
pub(crate) mod error;
pub(crate) mod services;
pub(crate) mod utils;
use crate::prelude::*;

pub(crate) async fn forward_channel<
    T1: 'static + Send + AsRef<str>,
    T2: 'static + Clone + Send + serde::Serialize,
>(
    app_handle: AppHandle,
) -> Result<OptionalSender<(T1, T2)>> {
    let (tx, mut rx) = tokio::sync::mpsc::channel::<(T1, T2)>(100);

    tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            let _ = app_handle.emit(msg.0.as_ref(), msg.1);
        }
    });

    Ok(OptionalSender(Some(tx)))
}

pub(crate) async fn forward_channel_with_name<T: 'static + Clone + Send + serde::Serialize>(
    app_handle: AppHandle,
    event_name: String,
) -> Result<OptionalSender<T>> {
    let (tx, mut rx) = tokio::sync::mpsc::channel::<T>(100);

    tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            let _ = app_handle.emit(&event_name, msg);
        }
    });

    Ok(OptionalSender(Some(tx)))
}
