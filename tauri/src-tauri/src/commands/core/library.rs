use appporter_core::library::{
    Libraries,
    app::App,
    database::AppDatabase,
};
use appporter_utils::config_file::ConfigFile as _;

use crate::prelude::*;

#[command(async)]
#[specta]
pub(crate) async fn get_libraries() -> Result<Libraries> {
    Libraries::read().await.map_cmd_err()
}

#[command(async)]
#[specta]
pub(crate) async fn get_all_apps() -> Result<Vec<App>> {
    AppDatabase::global()
        .await
        .map_cmd_err()?
        .get_all_apps()
        .await
        .map_cmd_err()
}
