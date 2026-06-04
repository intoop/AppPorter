use appporter_core::preferences::Preferences;
use appporter_utils::config_file::ConfigFile as _;

use crate::prelude::*;

#[command(async)]
#[specta]
#[tracing::instrument(err)]
pub(crate) async fn read_preferences() -> Result<Preferences> {
    Preferences::read().await.e()
}

#[command(async)]
#[specta]
#[tracing::instrument(skip(preferences), err)]
pub(crate) async fn save_preferences(preferences: Preferences) -> Result<()> {
    preferences.save().await.e()
}
