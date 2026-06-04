use appporter_app::integration::windows::{context_menu, elevate, theme};

use crate::prelude::*;

#[command(async)]
#[specta]
#[tracing::instrument(err)]
pub(crate) fn register_context_menu() -> Result<()> {
    context_menu::register().e()
}

#[command(async)]
#[specta]
#[tracing::instrument(err)]
pub(crate) fn unregister_context_menu() -> Result<()> {
    context_menu::unregister().e()
}

#[command(async)]
#[specta]
#[tracing::instrument(err)]
pub(crate) async fn elevate(revert: bool) -> Result<()> {
    elevate::elevate(revert).await.e()
}

#[command(async)]
#[specta]
#[tracing::instrument(err)]
pub(crate) async fn get_accent_color() -> Result<String> {
    theme::get_accent_color().e()
}
