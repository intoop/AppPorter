use appporter_core::library::{App, AppDatabase, Libraries};
use appporter_utils::config_file::ConfigFile as _;

use crate::prelude::*;

#[command(async)]
#[specta]
pub(crate) async fn index_apps() -> Result<()> {
    AppDatabase::global().await.e()?.index_apps().await.e()
}

#[command(async)]
#[specta]
pub(crate) async fn get_libraries() -> Result<Libraries> {
    Libraries::read().await.e()
}

#[command(async)]
#[specta]
pub(crate) async fn get_all_apps() -> Result<Vec<App>> {
    AppDatabase::global().await.e()?.get_all_apps().await.e()
}
