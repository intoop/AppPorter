use appporter_app::integration::{cli, context_menu, elevate, exit, theme};

use crate::prelude::*;

#[command(async)]
#[specta]
pub(crate) fn register_context_menu() -> Result<()> {
    context_menu::register().e()
}

#[command(async)]
#[specta]
pub(crate) fn unregister_context_menu() -> Result<()> {
    context_menu::unregister().e()
}

#[command(async)]
#[specta]
pub(crate) async fn elevate(revert: bool) -> Result<()> {
    elevate::elevate(revert).await.e()
}

#[command(async)]
#[specta]
pub(crate) async fn get_accent_color() -> Result<String> {
    theme::get_accent_color().e()
}
