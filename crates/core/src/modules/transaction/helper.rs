use appporter_utils::config_file::ConfigFile as _;

use crate::prelude::*;

pub async fn get_file_metadata(path: &str) -> Result<appporter_utils::metadata::ExeDetails> {
    appporter_utils::metadata::get(path).await
}

pub async fn extract(
    archive_path: &str,
    selected_path: &str,
    password: Option<&str>,
) -> Result<PathBuf> {
    appporter_utils::archive::extract_single_file(Path::new(archive_path), selected_path, password)
        .await
}

pub async fn get_library(library_path: Option<&str>) -> Result<PathBuf> {
    if let Some(path) = library_path {
        Ok(PathBuf::from(path))
    } else {
        let preferences = crate::preferences::Preferences::read()
            .await
            .context("Failed to read preferences")?;

        Ok(preferences.install_preferences.library_path)
    }
}

#[must_use]
pub fn join_paths(path1: &str, path2: &str) -> PathBuf {
    Path::new(path1).join(path2)
}
