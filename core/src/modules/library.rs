mod app;
mod update;
mod validation;

use std::ops::{Deref, DerefMut};

pub use app::*;
use app_porter_utils::disk;
pub use update::*;

use crate::prelude::*;

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, Type)]
#[serde(default)]
pub struct Library(pub Vec<LibraryApp>);

impl Library {
    pub async fn read() -> Result<Library> {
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
                            result.push(LibraryApp::from(app, &library).await?);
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

    pub async fn load() -> Result<Library> {
        let mut library = Library::read().await?;
        library.validate_installs().await?;
        library.clean_failed_operations().await?;
        Ok(library)
    }

    pub async fn has_link(&self, url: &str) -> bool {
        self.iter().any(|x| x.app.url == url)
    }

    pub async fn get_app(&self, id: &str) -> Result<LibraryApp> {
        if let Some(app) = self.iter().find(|x| x.app.id == id) {
            Ok(app.clone())
        } else {
            Err(err!("App with ID '{}' not found", id))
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

pub async fn get_libraries() -> Result<Vec<PathBuf>> {
    let mut libraries = Vec::new();

    for disk in disk::get_list().await? {
        let library_path = disk.mount_point.join("AppPorter-Library");
        if let Ok(mut dir) = tokio::fs::read_dir(&library_path).await
            && let Ok(Some(_)) = dir.next_entry().await
        {
            libraries.push(library_path);
        }
    }

    Ok(libraries)
}
