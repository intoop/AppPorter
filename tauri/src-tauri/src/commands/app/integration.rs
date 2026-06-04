#[cfg(windows)]
pub(crate) mod windows;

use appporter_app::integration::{cli, exit};

use crate::prelude::*;

#[command(async)]
#[specta]
#[tracing::instrument(err)]
pub(crate) async fn exit(code: i32) -> Result<()> {
    exit::exit(code).await.e()
}

#[command(async)]
#[specta]
#[tracing::instrument(skip(app_handle), err)]
pub(crate) async fn cli(app_handle: AppHandle) -> Result<()> {
    let tx = forward_channel(app_handle).await;
    cli::cli(&tx).await.e()
}
