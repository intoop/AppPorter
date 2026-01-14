use specta::specta;

use crate::prelude::*;

#[specta]
pub async fn file_metadata(path: String) -> appporter_utils::metadata::ExeDetails {
    appporter_utils::metadata::get(path).await.unwrap()
}
