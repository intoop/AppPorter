use appporter_utils::config_file::ConfigFile as _;
use uuid::Uuid;

use crate::{preferences::Preferences, prelude::*};

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, Type)]
#[serde(default)]
pub struct App {
    pub id: String,
    pub timestamp_add: String,
    pub timestamp_update: String,

    pub name: String,
    pub icon: Option<String>,
    pub publisher: Option<String>,
    pub version: Option<String>,

    pub library_path: Vec<PathBuf>,

    pub file_entries: Vec<(PathBuf, String)>,
    pub executable_entries: Vec<(PathBuf, ExecutableType)>,
    pub registry_entries: Vec<String>,
    pub path_entries: Vec<PathBuf>,
    pub shortcut_entries: Vec<PathBuf>,

    pub validation_status: AppValidationStatus,
}

impl App {
    pub async fn new() -> Result<App> {
        let preferences = Preferences::read()
            .await
            .context("Failed to read preferences")?;
        let mut app = App {
            library_path: vec![preferences.install_preferences.library_path],
            ..Default::default()
        };
        app.refresh()?;
        Ok(app)
    }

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

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Copy)]
#[serde(rename_all = "snake_case")]
pub enum ExecutableType {
    Gui,
    Cli,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, Type, Copy)]
#[serde(default)]
pub struct AppValidationStatus {
    pub file_entries_exist: bool,
    pub registry_entries_exist: bool,
    pub path_entries_exist: bool,
    pub shortcut_entries_exist: bool,
}
