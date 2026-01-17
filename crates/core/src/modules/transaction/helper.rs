use appporter_utils::config_file::ConfigFile as _;
use specta::specta;

use crate::prelude::*;

#[specta]
pub async fn get_file_metadata(path: &str) -> appporter_utils::metadata::ExeDetails {
    appporter_utils::metadata::get(path).await.unwrap()
}

#[specta]
pub async fn extract(archive_path: &str, selected_path: &str, password: Option<&str>) -> PathBuf {
    appporter_utils::archive::extract_single_file(Path::new(archive_path), selected_path, password)
        .await
        .unwrap()
}

#[specta]
pub async fn get_library(library_path: Option<&str>) -> PathBuf {
    if let Some(path) = library_path {
        PathBuf::from(path)
    } else {
        let preferences = crate::preferences::Preferences::read()
            .await
            .context("Failed to read preferences")
            .unwrap();

        preferences.install_preferences.library_path
    }
}

#[specta]
pub async fn join_paths(path1: &str, path2: &str) -> PathBuf {
    Path::new(path1).join(path2)
}
