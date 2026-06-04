use appporter_utils::windows::{file_viewer, icon, metadata, open, system_info};

use crate::prelude::*;

#[command(async)]
#[specta]
#[tracing::instrument(err)]
pub(crate) async fn get_disk_list() -> Result<Vec<system_info::Disk>> {
    system_info::get_disk_list().e()
}

#[command(async)]
#[specta]
#[tracing::instrument(err)]
pub(crate) async fn build_file_tree(
    path: &str,
    password: Option<&str>,
) -> Result<Vec<file_viewer::FileTreeNode>> {
    file_viewer::build_file_tree(path, password).await.e()
}

#[command(async)]
#[specta]
#[tracing::instrument(skip(tree), err)]
pub(crate) fn toggle_node_expansion(
    tree: Vec<file_viewer::FileTreeNode>,
    target_key: &str,
) -> Result<Vec<file_viewer::FileTreeNode>> {
    file_viewer::toggle_node_expansion(tree, target_key).e()
}

#[command(async)]
#[specta]
#[tracing::instrument(skip(nodes), err)]
pub(crate) fn flatten_tree(
    nodes: Vec<file_viewer::FileTreeNode>,
) -> Result<Vec<file_viewer::FileTreeNode>> {
    file_viewer::flatten_tree(&nodes).e()
}

#[command(async)]
#[specta]
#[tracing::instrument(err)]
pub(crate) async fn icon_to_base64(path: &str) -> Result<String> {
    icon::into_base64(path).await.e()
}

#[command(async)]
#[specta]
#[tracing::instrument(err)]
pub(crate) async fn get_metadata(input: &str) -> Result<metadata::ExeDetails> {
    metadata::get(input).await.e()
}

#[command(async)]
#[specta]
#[tracing::instrument(skip(app_handle), err)]
pub(crate) async fn open_program_from_archive(
    archive_path: &str,
    executable_path: &str,
    password: Option<&str>,
    app_handle: AppHandle,
) -> Result<()> {
    let tx = forward_channel_with_name(app_handle, "extract-progress".to_owned()).await;
    open::program_from_archive(Path::new(archive_path), executable_path, password, &tx)
        .await
        .e()
}
