mod app;
mod error;
pub mod update;
pub mod validation;

use std::ops::{Deref, DerefMut};

pub use app::*;
use app_porter_utils::disk;
pub use error::{LibraryError, LibraryResult};

use crate::prelude::*;

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, Type)]
#[serde(default)]
pub struct Library(pub Vec<LibraryApp>);

impl Library {
    pub async fn read() -> LibraryResult<Library> {
        let mut result = Vec::new();

        for library in get_libraries().await? {
            if let Ok(mut entries) = tokio::fs::read_dir(&library).await {
                while let Ok(Some(entry)) = entries.next_entry().await {
                    let path = entry.path();
                    if path.is_dir() {
                        let manifest_path = path.join("manifest.json");
                        let mut is_valid_app = false;

                        if manifest_path.exists()
                            && let Ok(manifest_content) =
                                tokio::fs::read_to_string(&manifest_path).await
                            && let Ok(app) = serde_json::from_str::<App>(&manifest_content)
                        {
                            result.push(LibraryApp::from(app, &library)?);
                            is_valid_app = true;
                        }

                        if !is_valid_app {
                            let _ = tokio::fs::remove_dir_all(&path).await;
                        }
                    }
                }
            }
        }

        Ok(Library(result))
    }

    pub async fn load() -> LibraryResult<Library> {
        let mut library = Library::read().await?;
        library.validate_installs().await?;
        library.clean_failed_operations().await?;
        Ok(library)
    }

    #[must_use]
    pub fn has_link(&self, url: &str) -> bool {
        self.iter().any(|x| x.app.url == url)
    }

    pub fn get_app(&self, id: &str) -> LibraryResult<LibraryApp> {
        if let Some(app) = self.iter().find(|x| x.app.id == id) {
            Ok(app.clone())
        } else {
            Err(LibraryError::AppNotFound { id: id.to_string() })
        }
    }
}

impl Deref for Library {
    type Target = Vec<LibraryApp>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for Library {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

pub async fn get_libraries() -> LibraryResult<Vec<PathBuf>> {
    let mut libraries = Vec::new();

    for disk in disk::get_list().map_err(LibraryError::GetLibraryPath)? {
        let library_path = disk.mount_point.join("AppPorter-Library");
        if let Ok(mut dir) = tokio::fs::read_dir(&library_path).await
            && let Ok(Some(_)) = dir.next_entry().await
        {
            libraries.push(library_path);
        }
    }

    Ok(libraries)
}
