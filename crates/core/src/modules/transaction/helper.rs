use std::result::Result;

use appporter_utils::id;
use specta::specta;
use utils::config_file::ConfigFile as _;

use crate::prelude::*;

fn is_preferred_executable(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    [
        ".exe", ".msi", ".bat", ".cmd", ".ps1", ".vbs", ".wsf", ".com", ".scr",
    ]
    .iter()
    .any(|ext| lower.ends_with(ext))
}

fn choose_default_child_path(nodes: &[utils::file_viewer::FileTreeNode]) -> Option<String> {
    let flat = utils::file_viewer::flatten_tree(nodes).ok()?;

    flat.iter()
        .find(|node| node.node_type == "file" && is_preferred_executable(&node.path))
        .map(|node| node.path.clone())
        .or_else(|| {
            flat.iter()
                .find(|node| node.node_type == "file")
                .map(|node| node.path.clone())
        })
        .or_else(|| {
            flat.iter()
                .find(|node| node.node_type == "directory")
                .map(|node| node.path.clone())
        })
}

#[specta]
pub(crate) async fn get_file_metadata(path: &str) -> Result<utils::metadata::ExeDetails, String> {
    utils::metadata::get(path).await.map_err(|e| e.to_string())
}

#[specta]
pub(crate) async fn extract_file(
    archive_path: &str,
    selected_path: &str,
    password: Option<&str>,
) -> Result<PathBuf, String> {
    let target_path = Path::new("");

    utils::archive::extract_file(
        Path::new(archive_path),
        selected_path,
        target_path,
        password,
    )
    .await
    .map_err(|e| e.to_string())?
    .commit()
    .await
    .map_err(|e| e.to_string())?;

    Ok(target_path.to_owned())
}

#[specta]
pub(crate) async fn get_library(library_path: Option<&str>) -> Result<PathBuf, String> {
    if let Some(path) = library_path {
        Ok(PathBuf::from(path))
    } else {
        let preferences = crate::preferences::Preferences::read()
            .await
            .map_err(|e| e.to_string())?;

        Ok(preferences.install_preferences.library_path)
    }
}

#[specta]
#[must_use]
pub(crate) fn join_paths(path1: &str, path2: &str) -> PathBuf {
    Path::new(path1).join(path2)
}

#[specta]
pub(crate) fn generate_app_id() -> Result<String, String> {
    id::generate().map_err(|e| e.to_string())
}

#[specta]
pub(crate) async fn select_path(path: &str) -> Result<String, String> {
    let nodes = utils::file_viewer::build_file_tree(path, None)
        .await
        .map_err(|e| e.to_string())?;

    choose_default_child_path(&nodes)
        .ok_or_else(|| format!("No selectable child path found in '{path}'"))
}

#[specta]
pub(crate) async fn archive_select_path(path: &str) -> Result<String, String> {
    let nodes = utils::file_viewer::build_file_tree(path, None)
        .await
        .map_err(|e| e.to_string())?;

    choose_default_child_path(&nodes)
        .ok_or_else(|| format!("No selectable child path found in archive '{path}'"))
}
