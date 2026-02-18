use specta::specta;
use utils::config_file::ConfigFile as _;

use crate::prelude::*;

#[specta]
pub async fn get_file_metadata(
    path: &str,
) -> std::result::Result<utils::metadata::ExeDetails, String> {
    utils::metadata::get(path).await.map_err(|e| e.to_string())
}

#[specta]
pub async fn extract_file(
    archive_path: &str,
    selected_path: &str,
    password: Option<&str>,
) -> std::result::Result<PathBuf, String> {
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
pub async fn get_library(library_path: Option<&str>) -> std::result::Result<PathBuf, String> {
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
pub fn join_paths(path1: &str, path2: &str) -> PathBuf {
    Path::new(path1).join(path2)
}
