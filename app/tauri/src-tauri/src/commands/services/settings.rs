use app_porter_app_services::settings::Settings;
use app_porter_utils::config_file::ConfigFile as _;

use crate::prelude::*;

#[command(async)]
#[specta]
pub(crate) async fn read_settings() -> Result<Settings> {
    Settings::read().await.map_cmd_err()
}

#[command(async)]
#[specta]
pub(crate) async fn save_settings(settings: Settings) -> Result<()> {
    settings.save().await.map_err(|e| Box::new(e.into()))
}
