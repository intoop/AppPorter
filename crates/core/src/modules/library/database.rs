use sqlx::{query, sqlite::SqlitePool};
use tokio::sync::OnceCell;
use utils::config_file::ConfigFile as _;

use super::{Libraries, app::App};
use crate::prelude::*;

#[derive(Debug, Clone)]
pub struct AppDatabase {
    pub(crate) pool: SqlitePool,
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
        query("DROP TABLE IF EXISTS app_index_v2")
            .execute(&self.pool)
            .await?;

        query(
            "
            CREATE TABLE IF NOT EXISTS app_index (
                id TEXT PRIMARY KEY NOT NULL,
                name TEXT NOT NULL,
                porter_id TEXT NOT NULL DEFAULT '',
                porter_version TEXT NOT NULL DEFAULT '',
                porter_entries_json TEXT NOT NULL DEFAULT '{}',
                manifest_path TEXT NOT NULL,
                last_modified INTEGER NOT NULL,
                data TEXT NOT NULL
            )
            ",
        )
        .execute(&self.pool)
        .await?;

        self.add_column_if_missing("app_index", "porter_id", "TEXT NOT NULL DEFAULT ''")
            .await?;
        self.add_column_if_missing("app_index", "porter_version", "TEXT NOT NULL DEFAULT ''")
            .await?;
        self.add_column_if_missing(
            "app_index",
            "porter_entries_json",
            "TEXT NOT NULL DEFAULT '{}'",
        )
        .await?;

        query("CREATE INDEX IF NOT EXISTS idx_app_index_porter_id ON app_index(porter_id)")
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    async fn add_column_if_missing(
        &self,
        table: &str,
        column: &str,
        definition: &str,
    ) -> Result<()> {
        use sqlx::Row as _;

        let pragma_sql = format!("PRAGMA table_info({table})");
        let rows = query(&pragma_sql).fetch_all(&self.pool).await?;
        let has_column = rows
            .iter()
            .any(|row| row.get::<String, _>(1).eq_ignore_ascii_case(column));

        if !has_column {
            let alter_sql = format!("ALTER TABLE {table} ADD COLUMN {column} {definition}");
            query(&alter_sql).execute(&self.pool).await?;
        }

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
        let porter_entries_json = serde_json::to_string(&app.porter_entries)?;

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
                SET name = ?, porter_id = ?, porter_version = ?, porter_entries_json = ?, manifest_path = ?, last_modified = ?, data = ?
                WHERE id = ?
                ",
            )
            .bind(&app.name)
            .bind(&app.porter_id)
            .bind(&app.porter_version)
            .bind(&porter_entries_json)
            .bind(manifest_path_str)
            .bind(last_modified)
            .bind(&content)
            .bind(&app.id)
            .execute(&self.pool)
            .await?;
        } else {
            query(
                "
                INSERT INTO app_index (
                    id,
                    name,
                    porter_id,
                    porter_version,
                    porter_entries_json,
                    manifest_path,
                    last_modified,
                    data
                )
                VALUES (?, ?, ?, ?, ?, ?, ?, ?)
                ",
            )
            .bind(&app.id)
            .bind(&app.name)
            .bind(&app.porter_id)
            .bind(&app.porter_version)
            .bind(&porter_entries_json)
            .bind(manifest_path_str)
            .bind(last_modified)
            .bind(&content)
            .execute(&self.pool)
            .await?;
        }

        Ok(())
    }

    pub async fn get_app_info(&self, id: &str) -> Result<Option<App>> {
        use sqlx::Row as _;

        let row = query("SELECT data FROM app_index WHERE id = ?")
            .bind(id)
            .fetch_optional(&self.pool)
            .await?;

        if let Some(row) = row {
            let data: String = row.get(0);
            Ok(Some(serde_json::from_str(&data)?))
        } else {
            Ok(None)
        }
    }

    pub async fn get_all_apps(&self) -> Result<Vec<App>> {
        use sqlx::Row as _;

        let rows = query("SELECT data FROM app_index")
            .fetch_all(&self.pool)
            .await?;

        let mut apps = Vec::new();
        for row in rows {
            let data: String = row.get(0);
            if let Ok(app) = serde_json::from_str(&data) {
                apps.push(app);
            }
        }

        Ok(apps)
    }

    pub async fn remove_app(&self, id: &str) -> Result<()> {
        query("DELETE FROM app_index WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}

static APP_DATABASE: OnceCell<AppDatabase> = OnceCell::const_new();
