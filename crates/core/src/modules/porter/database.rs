use sqlx::{query, sqlite::SqlitePool};
use tokio::sync::OnceCell;

use crate::{
    porter::js::{Config, JsPorter, Metadata, runtime},
    prelude::*,
};

#[derive(Debug, Clone)]
pub struct PorterDatabase {
    pub pool: SqlitePool,
}

impl PorterDatabase {
    pub async fn global() -> Result<&'static PorterDatabase> {
        PORTER_DATABASE.get_or_try_init(Self::init).await
    }

    pub async fn init() -> Result<Self> {
        let exe_path = std::env::current_exe().context("Failed to locate current executable path")?;
        let exe_dir = exe_path
            .parent()
            .map(Path::to_path_buf)
            .context("Failed to get executable directory")?;
        let db_path = exe_dir.join("porter_index.db");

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
            CREATE TABLE IF NOT EXISTS porter_metadata (
                name TEXT PRIMARY KEY NOT NULL,
                icon TEXT,
                version TEXT NOT NULL,
                author TEXT NOT NULL,
                description TEXT NOT NULL,
                file_path TEXT NOT NULL,
                last_modified INTEGER NOT NULL
            )
            ",
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn index_porters(&self, porters_dir: &str) -> Result<()> {
        let porters_path = Path::new(porters_dir);
        if !porters_path.exists() {
            return Ok(());
        }

        let entries = std::fs::read_dir(porters_path)?;

        for entry in entries {
            let entry = entry?;
            let path = entry.path();

            if path.extension().and_then(|s| s.to_str()) == Some("ts") {
                self.index_porter(&path).await?;
            }
        }

        Ok(())
    }

    async fn index_porter(&self, file_path: &Path) -> Result<()> {
        use sqlx::Row as _;

        let file_path_str = file_path.to_str().context("Invalid file path")?;

        let metadata_result = std::fs::metadata(file_path)?;
        let last_modified: i64 = metadata_result
            .modified()?
            .duration_since(std::time::UNIX_EPOCH)?
            .as_secs()
            .try_into()?;

        let file_name = file_path
            .file_stem()
            .and_then(|s| s.to_str())
            .context("Invalid file name")?;

        let existing: Option<(String, i64)> =
            query("SELECT name, last_modified FROM porter_metadata WHERE name = ?")
                .bind(file_name)
                .fetch_optional(&self.pool)
                .await?
                .map(|row| (row.get::<String, _>(0), row.get::<i64, _>(1)));

        if let Some((_, stored_modified)) = existing
            && stored_modified >= last_modified
        {
            return Ok(());
        }

        let metadata = runtime::extract_metadata(
            file_path
                .file_name()
                .and_then(|s| s.to_str())
                .context("Invalid file name")?,
        )
        .await?;

        if existing.is_some() {
            query(
                "
                UPDATE porter_metadata
                SET icon = ?, version = ?, author = ?, description = ?, file_path = ?, last_modified = ?
                WHERE name = ?
                ",
            )
            .bind(&metadata.icon)
            .bind(&metadata.version)
            .bind(&metadata.author)
            .bind(&metadata.description)
            .bind(file_path_str)
            .bind(last_modified)
            .bind(&metadata.name)
            .execute(&self.pool)
            .await?;
        } else {
            query(
                "
                INSERT INTO porter_metadata (name, icon, version, author, description, file_path, last_modified)
                VALUES (?, ?, ?, ?, ?, ?, ?)
                ",
            )
            .bind(&metadata.name)
            .bind(&metadata.icon)
            .bind(&metadata.version)
            .bind(&metadata.author)
            .bind(&metadata.description)
            .bind(file_path_str)
            .bind(last_modified)
            .execute(&self.pool)
            .await?;
        }

        Ok(())
    }

    pub async fn get_metadata(&self, name: &str) -> Result<Option<Metadata>> {
        use sqlx::Row as _;

        let row: Option<(String, Option<String>, String, String, String)> = query(
            "SELECT name, icon, version, author, description FROM porter_metadata WHERE name = ?",
        )
        .bind(name)
        .fetch_optional(&self.pool)
        .await?
        .map(|row| {
            (
                row.get::<String, _>(0),
                row.get::<Option<String>, _>(1),
                row.get::<String, _>(2),
                row.get::<String, _>(3),
                row.get::<String, _>(4),
            )
        });

        Ok(
            row.map(|(name, icon, version, author, description)| Metadata {
                name,
                icon,
                version,
                author,
                description,
            }),
        )
    }

    pub async fn get_porter(&self, name: &str) -> Result<Option<JsPorter>> {
        let Some(metadata) = self.get_metadata(name).await? else {
            return Ok(None);
        };

        let entries = runtime::extract_entries(name).await?;

        let config = Config {
            all: Vec::new(),
            archive: Vec::new(),
            dir: Vec::new(),
            executable: Vec::new(),
        };

        Ok(Some(JsPorter {
            metadata,
            entries,
            config,
        }))
    }

    pub async fn get_all_metadata(&self) -> Result<Vec<Metadata>> {
        use sqlx::Row as _;

        let rows: Vec<(String, Option<String>, String, String, String)> =
            query("SELECT name, icon, version, author, description FROM porter_metadata")
                .fetch_all(&self.pool)
                .await?
                .into_iter()
                .map(|row| {
                    (
                        row.get::<String, _>(0),
                        row.get::<Option<String>, _>(1),
                        row.get::<String, _>(2),
                        row.get::<String, _>(3),
                        row.get::<String, _>(4),
                    )
                })
                .collect();

        Ok(rows
            .into_iter()
            .map(|(name, icon, version, author, description)| Metadata {
                name,
                icon,
                version,
                author,
                description,
            })
            .collect())
    }
}

static PORTER_DATABASE: OnceCell<PorterDatabase> = OnceCell::const_new();
