use crate::configs::{App, Library, LibraryPackage, Package, Tool};
use anyhow::Result;
use std::{
    ops::{Deref, DerefMut},
    path::PathBuf,
};
use tokio::fs;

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

pub trait PackageItem {
    fn id(&self) -> &str;
    fn url(&self) -> &str;
    fn timestamp_add(&self) -> &str;
    fn timestamp_update(&self) -> &str;
    fn archive_password(&self) -> &Option<String>;
}

impl Package {
    pub fn as_item(&self) -> &dyn PackageItem {
        match self {
            Package::App(app) => app,
            Package::Tool(tool) => tool,
        }
    }
}

macro_rules! impl_package_item {
    ($type:ty) => {
        impl PackageItem for $type {
            fn id(&self) -> &str {
                &self.id
            }

            fn url(&self) -> &str {
                &self.url
            }

            fn timestamp_add(&self) -> &str {
                &self.timestamp_add
            }

            fn timestamp_update(&self) -> &str {
                &self.timestamp_update
            }

            fn archive_password(&self) -> &Option<String> {
                &self.archive_password
            }
        }
    };
}

impl_package_item!(App);
impl_package_item!(Tool);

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
