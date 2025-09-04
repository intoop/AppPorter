use crate::prelude::*;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use ts_rs::TS;
use uuid::Uuid;

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(default)]
pub struct LibraryApp {
    pub library_path: PathBuf,
    pub install_path: PathBuf,
    pub contents_path: PathBuf,
    pub full_exe_path: Option<PathBuf>,

    #[serde(flatten)]
    pub app: App,
}

impl LibraryApp {
    pub async fn new() -> Result<LibraryApp> {
        let mut lib_app = LibraryApp::default();
        lib_app.app.refresh().await?;
        Ok(lib_app)
    }

    pub async fn from(app: App, library_path: &Path) -> Result<LibraryApp> {
        let mut lib_app = LibraryApp {
            library_path: library_path.to_path_buf(),
            app,
            ..Default::default()
        };
        lib_app.refresh().await?;

        Ok(lib_app)
    }

    pub async fn refresh(&mut self) -> Result<()> {
        self.app.refresh().await?;

        let install_path = self.library_path.join(&self.app.id);
        let contents_path = install_path.join("Contents");
        let full_exe_path = if self.app.exe_path.is_some() {
            Some(
                contents_path.join(
                    &self
                        .app
                        .exe_path
                        .clone()
                        .ok_or(anyhow!("Unable to determine full_exe_path"))?,
                ),
            )
        } else {
            None
        };

        self.install_path = install_path;
        self.contents_path = contents_path;
        self.full_exe_path = full_exe_path;
        Ok(())
    }
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(default)]
pub struct App {
    pub id: String,
    pub timestamp_add: String,
    pub timestamp_update: String,
    pub url: String,
    pub archive_password: Option<String>,
    pub install_scope: InstallScope,

    pub exe_path: Option<PathBuf>,

    pub info: AppInfo,
    pub config: AppConfig,
    pub validation_status: AppValidationStatus,
    pub update_status: UpdateStatus,
}

impl App {
    pub async fn new() -> Result<App> {
        let mut app = App::default();
        app.refresh().await?;
        Ok(app)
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
pub struct AppInfo {
    pub name: String,
    pub icon: Option<String>,
    pub publisher: Option<String>,
    pub version: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(default)]
pub struct AppConfig {
    pub custom_icon: bool,
    pub desktop_shortcut: bool,
    pub start_menu_shortcut: bool,
    pub registry_key: bool,
    pub path_entries: Option<Vec<PathBuf>>,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(default)]
pub struct AppValidationStatus {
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
