use appporter_utils::{archive_preview, disk, download, env, icon, metadata, open, validation};

use crate::prelude::*;

#[command(async)]
#[specta]
pub(crate) async fn read_env() -> Result<env::Env> {
    env::Env::read().await.map_cmd_err()
}

#[command(async)]
#[specta]
pub(crate) async fn download_from_url(url: &str, app_handle: AppHandle) -> Result<PathBuf> {
    let (tx, mut rx) = tokio::sync::mpsc::channel(100);

    tokio::spawn(async move {
        while let Some(progress) = rx.recv().await {
            let _ = app_handle.emit("download-progress", progress);
        }
    });

    download::from_url(url, &OptionalSender(Some(tx)))
        .await
        .map_cmd_err()
}

#[command(async)]
#[specta]
pub(crate) async fn get_disk_list() -> Result<Vec<disk::Disk>> {
    disk::get_list().map_cmd_err()
}

#[command(async)]
#[specta]
pub(crate) async fn build_file_tree(
    path: &str,
    password: Option<&str>,
) -> Result<Vec<archive_preview::FileTreeNode>> {
    archive_preview::build_file_tree(path, password)
        .await
        .map_cmd_err()
}

#[command(async)]
#[specta]
pub(crate) fn toggle_node_expansion(
    tree: Vec<archive_preview::FileTreeNode>,
    target_key: &str,
) -> Result<Vec<archive_preview::FileTreeNode>> {
    archive_preview::toggle_node_expansion(tree, target_key).map_cmd_err()
}

#[allow(clippy::needless_pass_by_value)]
#[command(async)]
#[specta]
pub(crate) fn flatten_tree(
    nodes: Vec<archive_preview::FileTreeNode>,
) -> Result<Vec<archive_preview::FileTreeNode>> {
    archive_preview::flatten_tree(&nodes).map_cmd_err()
}

#[command(async)]
#[specta]
pub(crate) fn is_file(input: &str) -> Option<PathBuf> {
    validation::is_file(input)
}

#[command(async)]
#[specta]
pub(crate) async fn check_url(url_str: &str) -> Result<validation::UrlStatus> {
    validation::check_url(url_str).await.map_cmd_err()
}

#[command(async)]
#[specta]
pub(crate) async fn infer_source(
    input: &str,
    app_handle: AppHandle,
) -> Result<Option<(validation::InstallSource, Option<String>)>> {
    let (tx, mut rx) = tokio::sync::mpsc::channel(100);

    tokio::spawn(async move {
        while let Some(progress) = rx.recv().await {
            let _ = app_handle.emit("download-progress", progress);
        }
    });

    validation::infer_source(input, &OptionalSender(Some(tx)))
        .await
        .map_cmd_err()
}

#[command(async)]
#[specta]
pub(crate) async fn icon_to_base64(path: &str) -> Result<String> {
    icon::into_base64(path).await.map_cmd_err()
}

#[command(async)]
#[specta]
pub(crate) async fn get_metadata(input: metadata::ExePath) -> Result<metadata::ExeDetails> {
    metadata::get(input).await.map_cmd_err()
}

#[command(async)]
#[specta]
pub(crate) async fn open_program_from_archive(
    archive_path: &str,
    executable_path: &str,
    password: Option<&str>,
    app_handle: AppHandle,
) -> Result<()> {
    let (tx, mut rx) = tokio::sync::mpsc::channel(100);

    tokio::spawn(async move {
        while let Some(progress) = rx.recv().await {
            let _ = app_handle.emit("extract-progress", progress);
        }
    });

    open::program_from_archive(
        Path::new(archive_path),
        executable_path,
        password,
        &OptionalSender(Some(tx)),
    )
    .await
    .map_cmd_err()
}
