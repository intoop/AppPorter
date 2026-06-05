use appporter_app::integration::windows::{context_menu, elevate, theme};

use crate::prelude::*;

#[command(async)]
#[specta]
#[tracing::instrument(err, fields(trace_id = next_trace_id()))]
pub(crate) fn register_context_menu() -> CommandResult<()> {
    Ok(context_menu::register()?)
}

#[command(async)]
#[specta]
#[tracing::instrument(err, fields(trace_id = next_trace_id()))]
pub(crate) fn unregister_context_menu() -> CommandResult<()> {
    Ok(context_menu::unregister()?)
}

#[command(async)]
#[specta]
#[tracing::instrument(err, fields(trace_id = next_trace_id()))]
pub(crate) async fn elevate(revert: bool) -> CommandResult<()> {
    Ok(elevate::elevate(revert).await?)
}

#[command(async)]
#[specta]
#[tracing::instrument(err, fields(trace_id = next_trace_id()))]
pub(crate) async fn get_accent_color() -> CommandResult<String> {
    Ok(theme::get_accent_color()?)
}
