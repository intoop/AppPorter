use appporter_utils::id;
use utils::config_file::ConfigFile as _;

use crate::{porter::helpers::define_helpers, prelude::*};

fn is_preferred_executable(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    [
        ".exe", ".msi", ".bat", ".cmd", ".ps1", ".vbs", ".wsf", ".com", ".scr",
    ]
    .iter()
    .any(|ext| lower.ends_with(ext))
}

fn choose_default_child_path(
    nodes: &[utils::windows::file_viewer::FileTreeNode],
) -> Option<String> {
    let flat = utils::windows::file_viewer::flatten_tree(nodes).ok()?;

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

define_helpers! {
    #[json]
    async fn get_file_metadata(
        path: String,
    ) -> std::result::Result<utils::windows::metadata::ExeDetails, String> {
        utils::windows::metadata::get(&path)
            .await
            .map_err(|e| e.to_string())
    },
    #[text]
    async fn extract_file(
        archive_path: String,
        selected_path: String,
        password: Option<String>,
    ) -> std::result::Result<PathBuf, String> {
        let target_path = Path::new("");

        utils::windows::archive::extract_file(
            Path::new(&archive_path),
            &selected_path,
            target_path,
            password.as_deref(),
        )
        .await
        .map_err(|e| e.to_string())?
        .commit()
        .await
        .map_err(|e| e.to_string())?;

        Ok(target_path.to_owned())
    },
    #[text]
    async fn get_library(library_path: Option<String>) -> std::result::Result<PathBuf, String> {
        if let Some(path) = library_path {
            Ok(PathBuf::from(path))
        } else {
            let preferences = crate::preferences::Preferences::read()
                .await
                .map_err(|e| e.to_string())?;

            Ok(preferences.install_preferences.library_path)
        }
    },
    #[text]
    sync fn join_paths(path1: String, path2: String) -> std::result::Result<PathBuf, String> {
        if path1.is_empty() {
            return Err("path1 cannot be empty".to_owned());
        }

        if path2.is_empty() {
            return Err("path2 cannot be empty".to_owned());
        }

        Ok(Path::new(&path1).join(path2))
    },
    #[text]
    sync fn generate_app_id() -> std::result::Result<String, String> {
        id::generate().map_err(|e| e.to_string())
    },
    #[text]
    async fn select_path(path: String) -> std::result::Result<String, String> {
        let nodes = utils::windows::file_viewer::build_file_tree(&path, None)
            .await
            .map_err(|e| e.to_string())?;

        choose_default_child_path(&nodes)
            .ok_or_else(|| format!("No selectable child path found in '{path}'"))
    },
    #[text]
    async fn archive_select_path(path: String) -> std::result::Result<String, String> {
        let nodes = utils::windows::file_viewer::build_file_tree(&path, None)
            .await
            .map_err(|e| e.to_string())?;

        choose_default_child_path(&nodes)
            .ok_or_else(|| format!("No selectable child path found in archive '{path}'"))
    }
}
