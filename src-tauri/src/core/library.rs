mod app;
mod update;
mod validation;

use std::ops::{Deref, DerefMut};

pub(crate) use app::*;
pub(crate) use update::*;

use crate::{core::utils::get_disks, prelude::*};

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, Type)]
#[serde(default)]
pub(crate) struct Library(pub(crate) Vec<LibraryApp>);

impl Library {
    pub(crate) async fn read() -> Result<Library> {
        let mut result = Vec::new();

        for library in get_libraries().await? {
            if let Ok(mut entries) = fs::read_dir(&library).await {
                while let Ok(Some(entry)) = entries.next_entry().await {
                    let path = entry.path();
                    if path.is_dir() {
                        let manifest_path = path.join("manifest.json");
                        let mut is_valid_app = false;

                        if manifest_path.exists()
                            && let Ok(manifest_content) = fs::read_to_string(&manifest_path).await
                            && let Ok(app) = serde_json::from_str::<App>(&manifest_content)
                        {
                            result.push(LibraryApp::from(app, &library).await?);
                            is_valid_app = true;
                        }

                        if !is_valid_app {
                            let _ = fs::remove_dir_all(&path).await;
                        }
                    }
                }
            }
        }

        Ok(Library(result))
    }

    pub(crate) async fn load() -> Result<Library> {
        let mut library = Library::read().await?;
        library.validate_installs().await?;
        library.clean_failed_operations().await?;
        Ok(library)
    }

    pub(crate) async fn has_link(&self, url: &str) -> bool {
        self.iter().any(|x| x.app.url == url)
    }

    pub(crate) async fn get_app(&self, id: &str) -> Result<LibraryApp> {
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

pub(crate) async fn get_libraries() -> Result<Vec<PathBuf>> {
    let mut libraries = Vec::new();

    for disk in get_disks().await? {
        let library_path = disk.mount_point.join("AppPorter-Library");
        if let Ok(mut dir) = fs::read_dir(&library_path).await
            && let Ok(Some(_)) = dir.next_entry().await
        {
            libraries.push(library_path);
        }
    }

    Ok(libraries)
}

#[command(async)]
#[specta]
pub(crate) async fn load_library() -> Result<Library> {
    Library::load().await
}

#[command(async)]
#[specta]
pub(crate) async fn has_link(url: &str) -> Result<bool> {
    Ok(Library::load().await?.has_link(url).await)
}
