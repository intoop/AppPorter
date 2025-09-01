use super::*;
use crate::{prelude::*, utils::get_disks};
use std::ops::{Deref, DerefMut};

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(default)]
pub struct Library(pub(crate) Vec<LibraryApp>);

impl Library {
    pub async fn read() -> Result<Library> {
        let mut result = Vec::new();

        for library in get_libraries().await? {
            if let Ok(mut entries) = fs::read_dir(&library).await {
                while let Ok(Some(entry)) = entries.next_entry().await {
                    let path = entry.path();
                    if path.is_dir() {
                        let manifest_path = path.join("manifest.json");
                        if manifest_path.exists() {
                            if let Ok(manifest_content) = fs::read_to_string(&manifest_path).await {
                                if let Ok(app) = serde_json::from_str::<App>(&manifest_content) {
                                    result.push(LibraryApp {
                                        library_path: library.clone(),
                                        install_path: library.join(&app.id),
                                        contents_path: library.join(&app.id).join("Contents"),
                                        app,
                                    });
                                }
                            }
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
        Ok(library)
    }

    pub async fn add(config: LibraryApp) -> Result<()> {
        let mut config = config;
        config.app.refresh().await?;

        config.app.validation_status = AppValidationStatus {
            files_exist: true,
            registry_exist: true,
            path_entries_exist: true,
        };

        fs::write(
            config
                .library_path
                .join(&config.app.id)
                .join("manifest.json"),
            serde_json::to_string_pretty(&config.app)?,
        )
        .await?;

        Ok(())
    }

    pub async fn has_link(&self, url: &str) -> bool {
        self.iter().any(|x| x.app.url == url)
    }

    pub async fn get_app(&self, id: &str) -> Option<LibraryApp> {
        if let Some(app) = self.iter().find(|x| x.app.id == id) {
            return Some(app.clone());
        }
        None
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

    for disk in get_disks().await? {
        let library_path = disk.mount_point.join("AppPorter-Library");
        match fs::read_dir(&library_path).await {
            Ok(mut dir) => {
                if let Ok(Some(_)) = dir.next_entry().await {
                    libraries.push(library_path);
                }
            }
            Err(_) => {}
        }
    }

    Ok(libraries)
}
