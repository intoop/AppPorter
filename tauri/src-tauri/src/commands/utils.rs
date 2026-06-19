#[cfg(windows)]
pub(crate) mod windows;

use appporter_utils::{download, validation};

use crate::prelude::*;

#[command(async)]
#[specta]
#[tracing::instrument(skip(app_handle), err, fields(trace_id = next_trace_id()))]
pub(crate) async fn download_from_url(url: &str, app_handle: AppHandle) -> CommandResult<PathBuf> {
    let tx = channel::optional_watch::forward_with_name(app_handle, "download-progress".to_owned());
    Ok(download::from_url(url, &tx).await?)
}

#[command(async)]
#[specta]
#[tracing::instrument(fields(trace_id = next_trace_id()))]
pub(crate) fn is_file(input: &str) -> Option<PathBuf> {
    validation::is_file(input)
}

#[command(async)]
#[specta]
#[tracing::instrument(err, fields(trace_id = next_trace_id()))]
pub(crate) async fn check_url(url_str: &str) -> CommandResult<validation::UrlStatus> {
    Ok(validation::check_url(url_str).await?)
}
