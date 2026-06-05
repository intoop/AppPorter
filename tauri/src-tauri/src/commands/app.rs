#[cfg(windows)]
pub(crate) mod windows;

use appporter_app::{cli, exit, settings};
use appporter_utils::config_file::ConfigFile as _;

use crate::prelude::*;

#[command(async)]
#[specta]
#[tracing::instrument(err, fields(trace_id = next_trace_id()))]
pub(crate) async fn read_settings() -> CommandResult<settings::Settings> {
    Ok(settings::Settings::read().await?)
}

#[command(async)]
#[specta]
#[tracing::instrument(skip(settings), err, fields(trace_id = next_trace_id()))]
pub(crate) async fn save_settings(settings: settings::Settings) -> CommandResult<()> {
    Ok(settings.save().await?)
}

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
