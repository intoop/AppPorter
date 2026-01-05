use appporter_utils::{atomic_fs, config_file::ConfigFile as _};
use uuid::Uuid;

use crate::{preferences::Preferences, prelude::*};

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, Type)]
#[serde(default)]
pub struct LibraryApp {
    pub library_path: PathBuf,
    pub install_path: PathBuf,
    pub temp_path: PathBuf,
    pub contents_path: PathBuf,
    pub full_exe_path: Option<PathBuf>,

    #[serde(flatten)]
    pub app: App,
}

impl LibraryApp {
    pub async fn new() -> Result<LibraryApp> {
        let preferences = Preferences::read()
            .await
            .context("Failed to read preferences")?;
        let mut lib_app = LibraryApp {
            library_path: preferences.install_preferences.library_path,
            ..Default::default()
        };
        lib_app.app.refresh()?;
        lib_app.refresh()?;
        Ok(lib_app)
    }

    pub fn from(app: App, library_path: &Path) -> Result<LibraryApp> {
        let mut lib_app = LibraryApp {
            library_path: library_path.to_path_buf(),
            app,
            ..Default::default()
        };
        lib_app.refresh()?;

        Ok(lib_app)
    }

    pub fn refresh(&mut self) -> Result<()> {
        self.app.refresh()?;

        let install_path = self.library_path.join(&self.app.id);
        let temp_path = install_path.join("Temp");
        let contents_path = install_path.join("Contents");
        let full_exe_path = if self.app.exe_path.is_some() {
            Some(
                contents_path.join(
                    &self
                        .app
                        .exe_path
                        .clone()
                        .context("Unable to determine full executable path")?,
                ),
            )
        } else {
            None
        };

        self.install_path = install_path;
        self.temp_path = temp_path;
        self.contents_path = contents_path;
        self.full_exe_path = full_exe_path;
        Ok(())
    }

    pub async fn update_manifest(&mut self) -> Result<()> {
        let manifest_path = self.library_path.join(&self.app.id).join("manifest.json");

        if !self.install_path.exists() {
            tokio::fs::create_dir_all(&self.install_path)
                .await
                .with_context(|| {
                    format!(
                        "Failed to write manifest file {}",
                        self.install_path.display()
                    )
                })?;
        }

        let manifest_json = serde_json::to_string_pretty(&self.app)
            .context("Failed to serialize manifest to JSON")?;

        atomic_fs::async_write(&manifest_path, manifest_json.as_bytes())
            .await
            .context("Failed to write manifest atomic")?;

        let old_timestamp = self.app.timestamp_update.clone();
        self.app.timestamp_update = chrono::Utc::now().to_rfc3339();

        if old_timestamp != self.app.timestamp_update {
            let updated_json = serde_json::to_string_pretty(&self.app)
                .context("Failed to serialize manifest to JSON")?;
            atomic_fs::async_write(&manifest_path, updated_json.as_bytes())
                .await
                .context("Failed to write manifest atomic")?;
        }

        Ok(())
    }

    pub async fn open_app(&self) -> Result<()> {
        appporter_utils::open::program(
            &self
                .full_exe_path
                .clone()
                .context("Cannot open app: exe_path is not set")?,
        )
        .await
        .context("Failed to open program")?;
        Ok(())
    }

    pub async fn open_contents_folder(&self) -> Result<()> {
        appporter_utils::open::folder(&self.contents_path)
            .await
            .context("Failed to open folder")?;
        Ok(())
    }

    pub async fn open_registry(&self) -> Result<()> {
        appporter_utils::open::registry(&self.app.id, &self.app.scope)
            .await
            .context("Failed to open registry")?;
        Ok(())
    }
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, Type)]
#[serde(default)]
pub struct App {
    pub id: String,
    pub timestamp_add: String,
    pub timestamp_update: String,
    pub url: String,
    pub archive_password: Option<String>,
    pub scope: Scope,

    pub exe_path: Option<PathBuf>,

    pub info: AppInfo,
    pub config: AppConfig,

    pub validation_status: AppValidationStatus,
    pub update_status: UpdateStatus,
}

impl App {
    pub fn refresh(&mut self) -> Result<()> {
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

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, Type)]
#[serde(default)]
pub struct AppInfo {
    pub name: String,
    pub icon: Option<String>,
    pub publisher: Option<String>,
    pub version: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, Type)]
#[serde(default)]
pub struct AppConfig {
    pub custom_icon: bool,
    pub desktop_shortcut: bool,
    pub start_menu_shortcut: bool,
    pub registry_key: bool,
    pub path_entries: Option<Vec<PathBuf>>,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, Type, Copy)]
#[serde(default)]
pub struct AppValidationStatus {
    pub files_exist: bool,
    pub registry_exist: bool,
    pub path_entries_exist: bool,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, Type)]
#[serde(default)]
pub struct UpdateStatus {
    pub update_available: bool,
    pub last_final_url: String,
    pub last_etag: String,
    pub last_modify: String,
    pub last_check: String,
}
