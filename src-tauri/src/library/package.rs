use crate::prelude::*;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use ts_rs::TS;
use uuid::Uuid;

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(default)]
pub struct LibraryPackage {
    pub library_path: PathBuf,

    #[serde(flatten)]
    pub package: Package,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(default)]
pub struct Package {
    pub id: String,
    pub timestamp_add: String,
    pub timestamp_update: String,
    pub url: String,
    pub archive_password: Option<String>,
    pub install_scope: InstallScope,

    pub exe_path: Option<PathBuf>,

    pub info: PackageInfo,
    pub config: PackageConfig,
    pub validation_status: PackageValidationStatus,
    pub update_status: UpdateStatus,
}

impl Package {
    pub async fn new_package() -> Result<Package> {
        let mut package = Package::default();
        package.refresh().await?;
        Ok(package)
    }

    pub async fn refresh(&mut self) -> Result<()> {
        if self.id.is_empty() {
            self.id = Uuid::new_v4().to_string();
        }
        if self.timestamp_add.is_empty() {
            self.timestamp_add = chrono::Utc::now().to_rfc3339();
        }
        self.timestamp_update = chrono::Utc::now().to_rfc3339();
        Ok(())
    }
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(default)]
pub struct PackageInfo {
    pub name: String,
    pub icon: Option<String>,
    pub publisher: Option<String>,
    pub version: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(default)]
pub struct PackageConfig {
    pub custom_icon: bool,
    pub desktop_shortcut: bool,
    pub start_menu_shortcut: bool,
    pub registry_key: bool,
    pub path_entries: Option<Vec<PathBuf>>,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(default)]
pub struct PackageValidationStatus {
    pub files_exist: bool,
    pub registry_exist: bool,
    pub path_entries_exist: bool,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(default)]
pub struct UpdateStatus {
    pub update_available: bool,
    pub last_final_url: String,
    pub last_etag: String,
    pub last_modify: String,
    pub last_check: String,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum InstallScope {
    CurrentUser,
    AllUsers,
}

impl Default for InstallScope {
    fn default() -> Self {
        Self::AllUsers
    }
}
