use appporter_app::settings::Settings;
use appporter_utils::config_file::ConfigFile as _;

use crate::prelude::*;

#[command(async)]
#[specta]
#[tracing::instrument(err, fields(trace_id = next_trace_id()))]
pub(crate) async fn read_settings() -> CommandResult<Settings> {
    Ok(Settings::read().await?)
}

#[command(async)]
#[specta]
#[tracing::instrument(skip(settings), err, fields(trace_id = next_trace_id()))]
pub(crate) async fn save_settings(settings: Settings) -> CommandResult<()> {
    Ok(settings.save().await?)
}
