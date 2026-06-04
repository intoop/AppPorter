use appporter_app::settings::Settings;
use appporter_utils::config_file::ConfigFile as _;

use crate::prelude::*;

#[command(async)]
#[specta]
#[tracing::instrument(err)]
pub(crate) async fn read_settings() -> Result<Settings> {
    Settings::read().await.e()
}

#[command(async)]
#[specta]
#[tracing::instrument(skip(settings), err)]
pub(crate) async fn save_settings(settings: Settings) -> Result<()> {
    settings.save().await.e()
}
