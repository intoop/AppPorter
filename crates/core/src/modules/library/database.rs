use sqlx::{query, sqlite::SqlitePool};
use tokio::sync::OnceCell;
use utils::config_file::ConfigFile as _;

use super::{Libraries, app::App};
use crate::prelude::*;

#[derive(Debug, Clone)]
pub struct AppDatabase {
    pub pool: SqlitePool,
}

impl AppDatabase {
    pub async fn global() -> Result<&'static AppDatabase> {
        APP_DATABASE.get_or_try_init(Self::init).await
    }

    pub async fn init() -> Result<Self> {
        let exe_path =
            std::env::current_exe().context("Failed to locate current executable path")?;
        let exe_dir = exe_path
            .parent()
            .map(Path::to_path_buf)
            .context("Failed to get executable directory")?;
        let db_path = exe_dir.join("app_index.db");

        let opt = sqlx::sqlite::SqliteConnectOptions::new()
            .filename(db_path)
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
                timestamp_add TEXT NOT NULL,
                timestamp_update TEXT NOT NULL,
                name TEXT NOT NULL,
                icon TEXT,
                publisher TEXT,
                version TEXT,
                porter_id TEXT NOT NULL,
                porter_version TEXT NOT NULL,
                porter_author TEXT NOT NULL,
                library_path TEXT NOT NULL,
                forward_tasks TEXT NOT NULL,
                inverse_tasks TEXT NOT NULL,
                validation_status TEXT NOT NULL,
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

        for library in libraries.iter() {
            if !library.path.exists() {
                continue;
            }

            let entries = std::fs::read_dir(&library.path)?;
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

    pub async fn index_app(&self, manifest_path: &Path) -> Result<()> {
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
                SET timestamp_add = ?, timestamp_update = ?, name = ?, icon = ?, publisher = ?, version = ?,
                    porter_id = ?, porter_version = ?, porter_author = ?,
                    library_path = ?, forward_tasks = ?, inverse_tasks = ?,
                    validation_status = ?, manifest_path = ?, last_modified = ?
                WHERE id = ?
                ",
            )
            .bind(&app.timestamp_add)
            .bind(&app.timestamp_update)
            .bind(&app.name)
            .bind(&app.icon)
            .bind(&app.publisher)
            .bind(&app.version)
            .bind(&app.porter_id)
            .bind(&app.porter_version)
            .bind(&app.porter_author)
            .bind(serde_json::to_string(&app.library_path)?)
            .bind(serde_json::to_string(&app.forward_tasks)?)
            .bind(serde_json::to_string(&app.inverse_tasks)?)
            .bind(serde_json::to_string(&app.validation_status)?)
            .bind(manifest_path_str)
            .bind(last_modified)
            .bind(&app.id)
            .execute(&self.pool)
            .await?;
        } else {
            query(
                "
                INSERT INTO app_index (id, timestamp_add, timestamp_update, name, icon, publisher, version,
                    porter_id, porter_version, porter_author,
                    library_path, forward_tasks, inverse_tasks,
                    validation_status, manifest_path, last_modified)
                VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
                ",
            )
            .bind(&app.id)
            .bind(&app.timestamp_add)
            .bind(&app.timestamp_update)
            .bind(&app.name)
            .bind(&app.icon)
            .bind(&app.publisher)
            .bind(&app.version)
            .bind(&app.porter_id)
            .bind(&app.porter_version)
            .bind(&app.porter_author)
            .bind(serde_json::to_string(&app.library_path)?)
            .bind(serde_json::to_string(&app.forward_tasks)?)
            .bind(serde_json::to_string(&app.inverse_tasks)?)
            .bind(serde_json::to_string(&app.validation_status)?)
            .bind(manifest_path_str)
            .bind(last_modified)
            .execute(&self.pool)
            .await?;
        }

        Ok(())
    }

    pub async fn get_app_info(&self, id: &str) -> Result<Option<App>> {
        use sqlx::Row as _;

        let row = query(
            "SELECT id, timestamp_add, timestamp_update, name, icon, publisher, version,
                    porter_id, porter_version, porter_author,
                    library_path, forward_tasks, inverse_tasks, validation_status
             FROM app_index WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        if let Some(row) = row {
            Ok(Some(App {
                id: row.get(0),
                timestamp_add: row.get(1),
                timestamp_update: row.get(2),
                name: row.get(3),
                icon: row.get(4),
                publisher: row.get(5),
                version: row.get(6),
                porter_id: row.get(7),
                porter_version: row.get(8),
                porter_author: row.get(9),
                library_path: serde_json::from_str(&row.get::<String, _>(10))?,
                forward_tasks: serde_json::from_str(&row.get::<String, _>(11))?,
                inverse_tasks: serde_json::from_str(&row.get::<String, _>(12))?,
                validation_status: serde_json::from_str(&row.get::<String, _>(13))?,
            }))
        } else {
            Ok(None)
        }
    }

    pub async fn get_all_apps(&self) -> Result<Vec<App>> {
        use sqlx::Row as _;

        let rows = query(
            "SELECT id, timestamp_add, timestamp_update, name, icon, publisher, version,
                    porter_id, porter_version, porter_author,
                    library_path, forward_tasks, inverse_tasks, validation_status
             FROM app_index",
        )
        .fetch_all(&self.pool)
        .await?;

        let mut apps = Vec::new();
        for row in rows {
            apps.push(App {
                id: row.get(0),
                timestamp_add: row.get(1),
                timestamp_update: row.get(2),
                name: row.get(3),
                icon: row.get(4),
                publisher: row.get(5),
                version: row.get(6),
                porter_id: row.get(7),
                porter_version: row.get(8),
                porter_author: row.get(9),
                library_path: serde_json::from_str(&row.get::<String, _>(10))?,
                forward_tasks: serde_json::from_str(&row.get::<String, _>(11))?,
                inverse_tasks: serde_json::from_str(&row.get::<String, _>(12))?,
                validation_status: serde_json::from_str(&row.get::<String, _>(13))?,
            });
        }

        Ok(apps)
    }
}

static APP_DATABASE: OnceCell<AppDatabase> = OnceCell::const_new();
