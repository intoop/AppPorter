use appporter_utils::config_file::ConfigFile;
use sqlx::{query, sqlite::SqlitePool};
use uuid::Uuid;

use super::Libraries;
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

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub struct AppIndexInfo {
    pub id: String,
    pub name: String,
    pub icon: Option<String>,
    pub publisher: Option<String>,
    pub version: Option<String>,
}

#[derive(Debug, Clone)]
pub struct AppDatabase {
    pub pool: SqlitePool,
}

impl AppDatabase {
    pub async fn init() -> Result<Self> {
        let opt = sqlx::sqlite::SqliteConnectOptions::new()
            .filename("app_index.db")
            .create_if_missing(true);

        let pool = SqlitePool::connect_with(opt).await?;

        let db = Self { pool };
        db.create_tables().await?;

        Ok(db)
    }

    async fn create_tables(&self) -> Result<()> {
        query(
            "
            CREATE TABLE IF NOT EXISTS app_index (
                id TEXT PRIMARY KEY NOT NULL,
                name TEXT NOT NULL,
                icon TEXT,
                publisher TEXT,
                version TEXT,
                manifest_path TEXT NOT NULL,
                last_modified INTEGER NOT NULL
            )
            ",
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn index_apps(&self) -> Result<()> {
        let libraries = Libraries::read().await?;

        for library_path in libraries.iter() {
            if !library_path.exists() {
                continue;
            }

            let entries = std::fs::read_dir(library_path)?;

            for entry in entries {
                let entry = entry?;
                let path = entry.path();

                if path.is_dir() {
                    let manifest_path = path.join("manifest.json");
                    if manifest_path.exists() {
                        self.index_app(&manifest_path).await?;
                    }
                }
            }
        }

        Ok(())
    }

    async fn index_app(&self, manifest_path: &Path) -> Result<()> {
        use sqlx::Row as _;

        let manifest_path_str = manifest_path.to_str().context("Invalid manifest path")?;

        let metadata_result = std::fs::metadata(manifest_path)?;
        let last_modified: i64 = metadata_result
            .modified()?
            .duration_since(std::time::UNIX_EPOCH)?
            .as_secs()
            .try_into()?;

        let content = std::fs::read_to_string(manifest_path)?;
        let app: App = serde_json::from_str(&content)?;

        let existing: Option<(String, i64)> =
            query("SELECT id, last_modified FROM app_index WHERE id = ?")
                .bind(&app.id)
                .fetch_optional(&self.pool)
                .await?
                .map(|row| (row.get::<String, _>(0), row.get::<i64, _>(1)));

        if let Some((_, stored_modified)) = existing
            && stored_modified >= last_modified
        {
            return Ok(());
        }

        if existing.is_some() {
            query(
                "
                UPDATE app_index
                SET name = ?, icon = ?, publisher = ?, version = ?, manifest_path = ?, last_modified = ?
                WHERE id = ?
                ",
            )
            .bind(&app.name)
            .bind(&app.icon)
            .bind(&app.publisher)
            .bind(&app.version)
            .bind(manifest_path_str)
            .bind(last_modified)
            .bind(&app.id)
            .execute(&self.pool)
            .await?;
        } else {
            query(
                "
                INSERT INTO app_index (id, name, icon, publisher, version, manifest_path, last_modified)
                VALUES (?, ?, ?, ?, ?, ?, ?)
                ",
            )
            .bind(&app.id)
            .bind(&app.name)
            .bind(&app.icon)
            .bind(&app.publisher)
            .bind(&app.version)
            .bind(manifest_path_str)
            .bind(last_modified)
            .execute(&self.pool)
            .await?;
        }

        Ok(())
    }

    pub async fn get_app_info(&self, id: &str) -> Result<Option<AppIndexInfo>> {
        use sqlx::Row as _;

        let row: Option<(
            String,
            String,
            Option<String>,
            Option<String>,
            Option<String>,
        )> = query("SELECT id, name, icon, publisher, version FROM app_index WHERE id = ?")
            .bind(id)
            .fetch_optional(&self.pool)
            .await?
            .map(|row| {
                (
                    row.get::<String, _>(0),
                    row.get::<String, _>(1),
                    row.get::<Option<String>, _>(2),
                    row.get::<Option<String>, _>(3),
                    row.get::<Option<String>, _>(4),
                )
            });

        Ok(
            row.map(|(id, name, icon, publisher, version)| AppIndexInfo {
                id,
                name,
                icon,
                publisher,
                version,
            }),
        )
    }

    pub async fn get_all_apps(&self) -> Result<Vec<AppIndexInfo>> {
        use sqlx::Row as _;

        let rows: Vec<(
            String,
            String,
            Option<String>,
            Option<String>,
            Option<String>,
        )> = query("SELECT id, name, icon, publisher, version FROM app_index")
            .fetch_all(&self.pool)
            .await?
            .into_iter()
            .map(|row| {
                (
                    row.get::<String, _>(0),
                    row.get::<String, _>(1),
                    row.get::<Option<String>, _>(2),
                    row.get::<Option<String>, _>(3),
                    row.get::<Option<String>, _>(4),
                )
            })
            .collect();

        Ok(rows
            .into_iter()
            .map(|(id, name, icon, publisher, version)| AppIndexInfo {
                id,
                name,
                icon,
                publisher,
                version,
            })
            .collect())
    }
}
