use uuid::Uuid;

use crate::{core::utils, prelude::*};

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, Type)]
#[serde(default)]
pub(crate) struct LibraryApp {
    pub(crate) library_path: PathBuf,
    pub(crate) install_path: PathBuf,
    pub(crate) temp_path: PathBuf,
    pub(crate) backup_path: PathBuf,
    pub(crate) contents_path: PathBuf,
    pub(crate) full_exe_path: Option<PathBuf>,

    #[serde(flatten)]
    pub(crate) app: App,
}

impl LibraryApp {
    pub(crate) async fn new() -> Result<LibraryApp> {
        let mut lib_app = LibraryApp::default();
        lib_app.app.refresh().await?;
        Ok(lib_app)
    }

    pub(crate) async fn from(app: App, library_path: &Path) -> Result<LibraryApp> {
        let mut lib_app = LibraryApp {
            library_path: library_path.to_path_buf(),
            app,
            ..Default::default()
        };
        lib_app.refresh().await?;

        Ok(lib_app)
    }

    pub(crate) async fn acquire_operation_lock(&self) -> Result<()> {
        let lock_file = self.install_path.join(".operation.lock");
        
        for _ in 0..30 {
            if !lock_file.exists() {
                match fs::write(&lock_file, std::process::id().to_string()).await {
                    Ok(_) => return Ok(()),
                    Err(_) => tokio::time::sleep(tokio::time::Duration::from_millis(100)).await,
                }
            } else {
                tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
            }
        }
        
        Err(err!("Failed to acquire operation lock: another operation is in progress"))
    }

    pub(crate) async fn release_operation_lock(&self) {
        let lock_file = self.install_path.join(".operation.lock");
        let _ = fs::remove_file(&lock_file).await;
    }

    pub(crate) async fn refresh(&mut self) -> Result<()> {
        self.app.refresh().await?;

        let install_path = self.library_path.join(&self.app.id);
        let temp_path = install_path.join("Temp");
        let backup_path = install_path.join("Backup");
        let contents_path = install_path.join("Contents");
        let full_exe_path = if self.app.exe_path.is_some() {
            Some(
                contents_path.join(
                    &self
                        .app
                        .exe_path
                        .clone()
                        .ok_or(err!("Unable to determine full_exe_path"))?,
                ),
            )
        } else {
            None
        };

        self.install_path = install_path;
        self.temp_path = temp_path;
        self.backup_path = backup_path;
        self.contents_path = contents_path;
        self.full_exe_path = full_exe_path;
        Ok(())
    }

    pub(crate) async fn update_manifest(&mut self) -> Result<()> {
        self.refresh().await?;

        let manifest_path = self.install_path.join("manifest.json");
        let temp_manifest_path = self.install_path.join("manifest.json.tmp");
        let backup_manifest_path = self.install_path.join("manifest.json.bak");

        let manifest_content = serde_json::to_string_pretty(&self.app)?;

        fs::write(&temp_manifest_path, &manifest_content).await?;

        if manifest_path.exists() {
            if backup_manifest_path.exists() {
                fs::remove_file(&backup_manifest_path).await?;
            }
            fs::rename(&manifest_path, &backup_manifest_path).await?;
        }

        match fs::rename(&temp_manifest_path, &manifest_path).await {
            Ok(_) => {
                if backup_manifest_path.exists() {
                    let _ = fs::remove_file(&backup_manifest_path).await;
                }
                Ok(())
            }
            Err(e) => {
                if backup_manifest_path.exists() {
                    let _ = fs::rename(&backup_manifest_path, &manifest_path).await;
                }
                if temp_manifest_path.exists() {
                    let _ = fs::remove_file(&temp_manifest_path).await;
                }
                Err(e.into())
            }
        }
    }

    pub(crate) async fn open_app(&self) -> Result<()> {
        utils::open_program(
            &self
                .full_exe_path
                .clone()
                .ok_or(err!("Cannot open app: exe_path is not set"))?,
        )
        .await?;
        Ok(())
    }

    pub(crate) async fn open_contents_folder(&self) -> Result<()> {
        utils::open_folder(&self.contents_path).await?;
        Ok(())
    }

    pub(crate) async fn open_registry(&self) -> Result<()> {
        utils::open_registry(&self.app.id, &self.app.install_scope).await?;
        Ok(())
    }
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, Type)]
#[serde(default)]
pub(crate) struct App {
    pub(crate) id: String,
    pub(crate) timestamp_add: String,
    pub(crate) timestamp_update: String,
    pub(crate) url: String,
    pub(crate) archive_password: Option<String>,
    pub(crate) install_scope: InstallScope,

    pub(crate) exe_path: Option<PathBuf>,

    pub(crate) info: AppInfo,
    pub(crate) config: AppConfig,

    pub(crate) validation_status: AppValidationStatus,
    pub(crate) update_status: UpdateStatus,
    pub(crate) operation_status: Option<OperationStatus>,
}

impl App {
    pub(crate) async fn refresh(&mut self) -> Result<()> {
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
pub(crate) struct AppInfo {
    pub(crate) name: String,
    pub(crate) icon: Option<String>,
    pub(crate) publisher: Option<String>,
    pub(crate) version: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, Type)]
#[serde(default)]
pub(crate) struct AppConfig {
    pub(crate) custom_icon: bool,
    pub(crate) desktop_shortcut: bool,
    pub(crate) start_menu_shortcut: bool,
    pub(crate) registry_key: bool,
    pub(crate) path_entries: Option<Vec<PathBuf>>,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, Type)]
#[serde(default)]
pub(crate) struct AppValidationStatus {
    pub(crate) files_exist: bool,
    pub(crate) registry_exist: bool,
    pub(crate) path_entries_exist: bool,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, Type)]
#[serde(default)]
pub(crate) struct UpdateStatus {
    pub(crate) update_available: bool,
    pub(crate) last_final_url: String,
    pub(crate) last_etag: String,
    pub(crate) last_modify: String,
    pub(crate) last_check: String,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(crate) enum OperationStatus {
    Installing,
    Uninstalling,
    Updating,
    Repairing,
    Modifying,
    Reinstalling,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
#[derive(Default)]
pub(crate) enum InstallScope {
    CurrentUser,
    #[default]
    AllUsers,
}

#[command(async)]
#[specta]
pub(crate) async fn open_app(app: LibraryApp) -> Result<()> {
    app.open_app().await?;
    Ok(())
}

#[command(async)]
#[specta]
pub(crate) async fn open_contents_folder(app: LibraryApp) -> Result<()> {
    app.open_contents_folder().await?;
    Ok(())
}

#[command(async)]
#[specta]
pub(crate) async fn open_app_registry(app: LibraryApp) -> Result<()> {
    app.open_registry().await?;
    Ok(())
}
