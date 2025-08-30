use super::*;
use crate::{prelude::*, utils::get_partitions};
use std::ops::{Deref, DerefMut};

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(default)]
pub struct Library(pub(crate) Vec<LibraryPackage>);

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
                                if let Ok(package) =
                                    serde_json::from_str::<Package>(&manifest_content)
                                {
                                    result.push(LibraryPackage {
                                        library_path: library.clone(),
                                        package,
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
        let library = Library::read().await?;
        Ok(library)
    }

    pub async fn add(config: LibraryPackage) -> Result<()> {
        let mut config = config;
        config.package.refresh().await?;

        config.package.validation_status = PackageValidationStatus {
            files_exist: true,
            registry_exist: true,
            path_entries_exist: true,
        };

        fs::write(
            config
                .library_path
                .join(&config.package.id)
                .join("manifest.json"),
            serde_json::to_string_pretty(&config.package)?,
        )
        .await?;

        Ok(())
    }

    pub async fn has_link(&self, url: &str) -> bool {
        self.iter().any(|x| x.package.url == url)
    }

    pub async fn get_package(&self, id: &str) -> Option<LibraryPackage> {
        if let Some(package) = self.iter().find(|x| x.package.id == id) {
            return Some(package.clone());
        }
        None
    }
}

impl Deref for Library {
    type Target = Vec<LibraryPackage>;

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

    for partition in get_partitions().await? {
        let library_path = partition.mount_point.join("PackPorter-Library");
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
