#[cfg(windows)]
pub(crate) mod windows;

use appporter_app::integration::{cli, exit};

use crate::prelude::*;

#[command(async)]
#[specta]
#[tracing::instrument(err, fields(trace_id = next_trace_id()))]
pub(crate) async fn exit(code: i32) -> CommandResult<()> {
    Ok(exit::exit(code).await?)
}

#[command(async)]
#[specta]
#[tracing::instrument(skip(app_handle), err, fields(trace_id = next_trace_id()))]
pub(crate) async fn cli(app_handle: AppHandle) -> CommandResult<()> {
    let tx = forward_channel(app_handle).await;
    Ok(cli::cli(&tx).await?)
}
