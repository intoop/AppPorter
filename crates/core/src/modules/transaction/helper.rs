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
