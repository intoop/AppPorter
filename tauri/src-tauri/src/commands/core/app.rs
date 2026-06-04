use appporter_core::app::{App, AppDatabase};

use crate::prelude::*;

#[command(async)]
#[specta]
#[tracing::instrument(err)]
pub(crate) async fn init_app_database() -> Result<Vec<App>> {
    AppDatabase::init().await.e()?.list_apps().await.e()
}
