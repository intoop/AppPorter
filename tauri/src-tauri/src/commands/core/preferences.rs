use app_porter_core::preferences::Preferences;
use app_porter_utils::config_file::ConfigFile as _;

use crate::prelude::*;

#[command(async)]
#[specta]
pub(crate) async fn read_preferences() -> Result<Preferences> {
    Preferences::read().await.map_cmd_err()
}

#[command(async)]
#[specta]
pub(crate) async fn save_preferences(preferences: Preferences) -> Result<()> {
    preferences.save().await.map_cmd_err()
}
