use appporter_utils::windows::{file_metadata, file_viewer, icon, open, system_info};

use crate::prelude::*;

#[command(async)]
#[specta]
#[tracing::instrument(err, fields(trace_id = next_trace_id()))]
pub(crate) async fn get_disk_list() -> CommandResult<Vec<system_info::Disk>> {
    Ok(system_info::get_disk_list()?)
}

#[command(async)]
#[specta]
#[tracing::instrument(err, fields(trace_id = next_trace_id()))]
pub(crate) async fn build_file_tree(
    path: &str,
    password: Option<&str>,
) -> CommandResult<Vec<file_viewer::FileTreeNode>> {
    Ok(file_viewer::build_file_tree(path, password).await?)
}

#[command(async)]
#[specta]
#[tracing::instrument(skip(tree), err, fields(trace_id = next_trace_id()))]
pub(crate) fn toggle_node_expansion(
    tree: Vec<file_viewer::FileTreeNode>,
    target_key: &str,
) -> CommandResult<Vec<file_viewer::FileTreeNode>> {
    Ok(file_viewer::toggle_node_expansion(tree, target_key)?)
}

#[command(async)]
#[specta]
#[tracing::instrument(skip(nodes), err, fields(trace_id = next_trace_id()))]
pub(crate) fn flatten_tree(
    nodes: Vec<file_viewer::FileTreeNode>,
) -> CommandResult<Vec<file_viewer::FileTreeNode>> {
    Ok(file_viewer::flatten_tree(&nodes)?)
}

#[command(async)]
#[specta]
#[tracing::instrument(err, fields(trace_id = next_trace_id()))]
pub(crate) async fn icon_to_base64(path: &str) -> CommandResult<String> {
    Ok(icon::into_base64(path).await?)
}

#[command(async)]
#[specta]
#[tracing::instrument(err, fields(trace_id = next_trace_id()))]
pub(crate) async fn get_file_metadata(input: &str) -> CommandResult<file_metadata::ExeDetails> {
    Ok(file_metadata::get(input).await?)
}

#[command(async)]
#[specta]
#[tracing::instrument(skip(app_handle), err, fields(trace_id = next_trace_id()))]
pub(crate) async fn open_program_from_archive(
    archive_path: &str,
    executable_path: &str,
    password: Option<&str>,
    app_handle: AppHandle,
) -> CommandResult<()> {
    let tx = channel::optional_watch::forward_with_name(app_handle, "extract-progress".to_owned());
    Ok(open::program_from_archive(Path::new(archive_path), executable_path, password, &tx).await?)
}
