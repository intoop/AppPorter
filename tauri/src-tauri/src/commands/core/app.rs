use appporter_core::app::{App, AppDatabase};

use crate::prelude::*;

#[command(async)]
#[specta]
#[tracing::instrument(err)]
pub(crate) async fn init_app_database() -> CommandResult<Vec<App>> {
    let app_database = AppDatabase::init().await?;
    Ok(app_database.list_apps().await?)
}
