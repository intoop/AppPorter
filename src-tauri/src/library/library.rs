use super::*;
use crate::prelude::*;
use std::ops::{Deref, DerefMut};
use tokio::fs;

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
                                if let Ok(app) = serde_json::from_str::<App>(&manifest_content) {
                                    result.push(LibraryPackage {
                                        library_path: library.clone(),
                                        package: Package::App(app),
                                    });
                                } else if let Ok(tool) =
                                    serde_json::from_str::<Tool>(&manifest_content)
                                {
                                    result.push(LibraryPackage {
                                        library_path: library.clone(),
                                        package: Package::Tool(tool),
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
        config.package.refresh().await?;
        match config.package.clone() {
            Package::App(mut app) => {
                app.validation_status = AppValidationStatus {
                    exe_exists: true,
                    desktop_shortcut_exists: true,
                    start_menu_shortcut_exists: true,
                    registry_valid: true,
                    path_exists: true,
                };

                fs::write(
                    config.library_path.join(&app.id).join("manifest.json"),
                    serde_json::to_string_pretty(&app)?,
                )
                .await?;
            }
            Package::Tool(mut tool) => {
                tool.validation_status = ToolValidationStatus {
                    files_exists: true,
                    path_exists: true,
                };

                fs::write(
                    config.library_path.join(&tool.id).join("manifest.json"),
                    serde_json::to_string_pretty(&tool)?,
                )
                .await?;
            }
        }
        Ok(())
    }

    pub async fn has_link(&self, url: &str) -> bool {
        self.iter().any(|x| x.package.as_item().url() == url)
    }

    pub async fn get_package(&self, id: &str) -> Option<LibraryPackage> {
        if let Some(package) = self.iter().find(|x| x.package.as_item().id() == id) {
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

    for drive_letter in 'A'..='Z' {
        let drive_path = format!(r"{drive_letter}:\");
        let library_path = PathBuf::from(drive_path).join("PackPorter-Library");

        if library_path.exists() && library_path.is_dir() {
            libraries.push(library_path);
        }
    }

    Ok(libraries)
}
