use appporter_utils::{id, types::ExecutableType};
use utils::config_file::ConfigFile as _;

use crate::{
    moderator::Entries,
    preferences::Preferences,
    prelude::*,
    transaction::task::{Forward, Inverse, CategoryEnum},
};

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, Type)]
#[serde(default)]
pub struct App {
    pub(crate) id: String,
    pub(crate) timestamp_add: String,
    pub(crate) timestamp_update: String,

    pub(crate) name: String,
    pub(crate) icon: Option<String>,
    pub(crate) publisher: Option<String>,
    pub(crate) version: Option<String>,

    pub(crate) porter_id: String,
    pub(crate) porter_version: String,
    pub(crate) porter_entries: Entries,

    pub(crate) library_path: PathBuf,

    pub(crate) forward_tasks: Vec<CategoryEnum<Forward>>,
    pub(crate) inverse_tasks: Vec<CategoryEnum<Inverse>>,

    pub(crate) validation_status: AppValidationStatus,
}

impl App {
    pub async fn from(new_app: NewApp) -> Result<App> {
        let preferences = Preferences::read()
            .await
            .context("Failed to read preferences")?;

        let mut app = App {
            id: new_app.id,
            name: new_app.name,
            icon: new_app.icon,
            publisher: new_app.publisher,
            version: new_app.version,
            porter_id: new_app.porter_id,
            porter_version: new_app.porter_version,
            porter_entries: new_app.porter_entries,
            library_path: preferences.install_preferences.library_path,
            ..Default::default()
        };
        app.derive_info()?;
        Ok(app)
    }

    pub fn derive_info(&mut self) -> Result<()> {
        if self.id.is_empty() {
            self.id = id::generate()?;
        }
        if self.timestamp_add.is_empty() {
            self.timestamp_add = chrono::Utc::now().to_rfc3339();
        }
        self.timestamp_update = chrono::Utc::now().to_rfc3339();
        Ok(())
    }

    pub async fn create(&self) -> Result<()> {
        let app_dir = self.library_path.join(&self.id);
        let manifest_path = app_dir.join("manifest.json");
        let manifest_content = serde_json::to_string_pretty(self)?;

        tokio::task::spawn_blocking(move || {
            std::fs::create_dir_all(&app_dir)
                .with_context(|| format!("Failed to create app directory {}", app_dir.display()))?;
            std::fs::write(&manifest_path, manifest_content)
                .with_context(|| format!("Failed to write manifest {}", manifest_path.display()))?;
            Ok::<_, anyhow::Error>(())
        })
        .await??;

        let db = crate::library::database::AppDatabase::global().await?;
        db.index_app(&self.library_path.join(&self.id).join("manifest.json"))
            .await?;

        Ok(())
    }

    pub async fn remove(app_id: &str) -> Result<()> {
        let db = crate::library::database::AppDatabase::global().await?;
        let app = db.get_app_info(app_id).await?.context("App not found")?;

        let manifest_path = app.library_path.join(&app.id).join("manifest.json");
        let app_dir = manifest_path
            .parent()
            .context("Failed to get app directory")?
            .to_path_buf();

        tokio::task::spawn_blocking(move || {
            if app_dir.exists() {
                std::fs::remove_dir_all(&app_dir).with_context(|| {
                    format!("Failed to remove app directory {}", app_dir.display())
                })?;
            }
            Ok::<_, anyhow::Error>(())
        })
        .await??;

        db.remove_app(app_id).await?;

        Ok(())
    }

    pub async fn modify(&mut self) -> Result<()> {
        self.timestamp_update = chrono::Utc::now().to_rfc3339();

        let manifest_path = self.library_path.join(&self.id).join("manifest.json");
        let manifest_content = serde_json::to_string_pretty(self)?;

        tokio::task::spawn_blocking({
            let manifest_path = manifest_path.clone();
            move || {
                std::fs::write(&manifest_path, manifest_content).with_context(|| {
                    format!("Failed to write manifest {}", manifest_path.display())
                })?;
                Ok::<_, anyhow::Error>(())
            }
        })
        .await??;

        let db = crate::library::database::AppDatabase::global().await?;
        db.index_app(&manifest_path).await?;

        Ok(())
    }
}
#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, Type)]
#[serde(default)]
pub struct NewApp {
    pub(crate) id: String,

    pub(crate) name: String,
    pub(crate) icon: Option<String>,
    pub(crate) publisher: Option<String>,
    pub(crate) version: Option<String>,
    pub(crate) porter_id: String,
    pub(crate) porter_version: String,
    pub(crate) porter_entries: Entries,

    pub(crate) entry_points: Vec<EntryPoint>,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, Type)]
#[serde(default)]
pub(crate) struct EntryPoint {
    pub(crate) name: String,
    pub(crate) path: PathBuf,
    pub(crate) executable_type: ExecutableType,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, Type, Copy)]
#[serde(default)]
pub(crate) struct AppValidationStatus {
    pub(crate) file_entries_exist: bool,
    pub(crate) registry_entries_exist: bool,
    pub(crate) path_entries_exist: bool,
    pub(crate) shortcut_entries_exist: bool,
}
