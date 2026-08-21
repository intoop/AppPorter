use crate::prelude::*;

#[command(async)]
#[specta]
#[tracing::instrument(err, fields(trace_id = next_trace_id()))]
pub(crate) async fn icon_to_base64(path: &str) -> CommandResult<String> {
    Ok(appporter_core::config::icon::from_path(path).await?)
}
