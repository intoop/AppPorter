use appporter_utils::{id, types::ExecutableType};
use utils::config_file::ConfigFile as _;

use crate::{
    preferences::Preferences,
    prelude::*,
    transaction::task::{Forward, Inverse, Task},
};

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

    pub porter_id: String,
    pub porter_version: String,
    pub porter_author: String,

    pub library_path: PathBuf,

    pub forward_tasks: Vec<Task<Forward>>,
    pub inverse_tasks: Vec<Task<Inverse>>,

    pub validation_status: AppValidationStatus,
}

impl App {
    pub async fn new() -> Result<App> {
        let preferences = Preferences::read()
            .await
            .context("Failed to read preferences")?;
        let mut app = App {
            library_path: preferences.install_preferences.library_path,
            ..Default::default()
        };
        app.refresh()?;
        Ok(app)
    }

    pub fn refresh(&mut self) -> Result<()> {
        if self.id.is_empty() {
            self.id = id::generate()?;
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
pub struct NewApp {
    pub id: String,

    pub name: String,
    pub icon: Option<String>,
    pub publisher: Option<String>,
    pub version: Option<String>,

    pub entry_points: Vec<EntryPoint>,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, Type)]
#[serde(default)]
pub struct EntryPoint {
    pub name: String,
    pub path: PathBuf,
    pub executable_type: ExecutableType,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, Type, Copy)]
#[serde(default)]
pub struct AppValidationStatus {
    pub file_entries_exist: bool,
    pub registry_entries_exist: bool,
    pub path_entries_exist: bool,
    pub shortcut_entries_exist: bool,
}
