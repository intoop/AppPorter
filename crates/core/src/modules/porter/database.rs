use sqlx::{
    FromRow, Row as _, query, query_as,
    sqlite::{SqlitePool, SqliteRow},
};
use tokio::sync::OnceCell;

use crate::{
    entry::{Entries, EntryInput, is_entry_supported},
    porter::{Metadata, Porter},
    prelude::*,
};

#[derive(Debug)]
pub struct PorterDatabase {
    pub(crate) pool: SqlitePool,
}

impl<'r> FromRow<'r, SqliteRow> for Metadata {
    fn from_row(row: &'r SqliteRow) -> sqlx::Result<Self> {
        Ok(Self {
            name: row.try_get("name")?,
            icon: row.try_get("icon")?,
            version: row.try_get("version")?,
            author: row.try_get("author")?,
            description: row.try_get("description")?,
        })
    }
}

impl PorterDatabase {
    #[tracing::instrument(err)]
    pub async fn global() -> Result<&'static Self> {
        PORTER_DATABASE.get_or_try_init(Self::init).await
    }

    #[tracing::instrument(err)]
    pub async fn init() -> Result<Self> {
        let exe_path = std::env::current_exe()?;
        let exe_dir = exe_path
            .parent()
            .map(Path::to_path_buf)
            .ok_or(CoreError::ExecutableDirectoryUnavailable)?;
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
                identifier TEXT PRIMARY KEY NOT NULL,
                name TEXT NOT NULL,
                icon TEXT,
                version TEXT NOT NULL,
                author TEXT NOT NULL,
                description TEXT NOT NULL,
                entries_json TEXT NOT NULL DEFAULT '{}',
                file_path TEXT NOT NULL,
                last_modified INTEGER NOT NULL
            )
            ",
        )
        .execute(&self.pool)
        .await?;

        self.add_column_if_missing().await?;

        Ok(())
    }

    async fn add_column_if_missing(&self) -> Result<()> {
        let rows = query("PRAGMA table_info(porter_metadata)")
            .fetch_all(&self.pool)
            .await?;
        let has_column = rows.iter().any(|row| {
            row.get::<String, _>("name")
                .eq_ignore_ascii_case("entries_json")
        });

        if !has_column {
            query("ALTER TABLE porter_metadata ADD COLUMN entries_json TEXT NOT NULL DEFAULT '{}'")
                .execute(&self.pool)
                .await?;
        }

        Ok(())
    }

    #[tracing::instrument(skip(self), err)]
    pub async fn index_porters(&self) -> Result<()> {
        let porters_path = Porter::resolve_porters_dir()?;
        if !porters_path.exists() {
            return Ok(());
        }

        let entries = std::fs::read_dir(&porters_path)?;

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
        let file_path_str = file_path
            .to_str()
            .ok_or_else(|| CoreError::InvalidUtf8Path {
                path: file_path.to_path_buf(),
            })?;

        let metadata_result = std::fs::metadata(file_path)?;
        let last_modified: i64 = metadata_result
            .modified()?
            .duration_since(std::time::UNIX_EPOCH)?
            .as_secs()
            .try_into()?;

        let porter = Porter::from_path(file_path).await?;
        let identifier = &porter.identifier;
        let metadata = porter.metadata;
        let entries = porter.entries;
        let entries_json = serde_json::to_string(&entries)?;

        let existing =
            query_as::<_, (i64,)>("SELECT last_modified FROM porter_metadata WHERE identifier = ?")
                .bind(identifier)
                .fetch_optional(&self.pool)
                .await?;

        if let Some((stored_modified,)) = existing
            && stored_modified >= last_modified
        {
            return Ok(());
        }

        query(
            "
            INSERT INTO porter_metadata (
                identifier,
                name,
                icon,
                version,
                author,
                description,
                entries_json,
                file_path,
                last_modified
            )
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(identifier) DO UPDATE SET
                name = excluded.name,
                icon = excluded.icon,
                version = excluded.version,
                author = excluded.author,
                description = excluded.description,
                entries_json = excluded.entries_json,
                file_path = excluded.file_path,
                last_modified = excluded.last_modified
            ",
        )
        .bind(identifier)
        .bind(&metadata.name)
        .bind(&metadata.icon)
        .bind(&metadata.version)
        .bind(&metadata.author)
        .bind(&metadata.description)
        .bind(entries_json)
        .bind(file_path_str)
        .bind(last_modified)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    #[tracing::instrument(skip(self), err)]
    pub async fn get_metadata(&self, identifier: &str) -> Result<Option<Metadata>> {
        query_as::<_, Metadata>(
            "SELECT name, icon, version, author, description FROM porter_metadata WHERE identifier = ?",
        )
        .bind(identifier)
        .fetch_optional(&self.pool)
        .await
        .map_err(Into::into)
    }

    #[tracing::instrument(skip(self), err)]
    pub async fn get_all_metadata(&self) -> Result<Vec<Metadata>> {
        query_as::<_, Metadata>(
            "SELECT name, icon, version, author, description FROM porter_metadata",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(Into::into)
    }

    #[tracing::instrument(skip(self), err)]
    pub async fn get_entries(&self, identifier: &str) -> Result<Option<Entries>> {
        query_as::<_, (String,)>("SELECT entries_json FROM porter_metadata WHERE identifier = ?")
            .bind(identifier)
            .fetch_optional(&self.pool)
            .await?
            .map(|(entries_json,)| {
                serde_json::from_str::<Entries>(&entries_json).map_err(Into::into)
            })
            .transpose()
    }

    #[tracing::instrument(skip(self, entry_input), err)]
    pub async fn get_matching_porters(
        &self,
        entry_input: &EntryInput,
    ) -> Result<Option<Vec<Porter>>> {
        let rows =
            query_as::<_, (String, String)>("SELECT entries_json, file_path FROM porter_metadata")
                .fetch_all(&self.pool)
                .await?;
        let mut matched = Vec::new();

        for (entries_json, file_path) in rows {
            let Ok(entries) = serde_json::from_str::<Entries>(&entries_json) else {
                continue;
            };

            if is_entry_supported(&entries, entry_input) {
                matched.push(Porter::from_path(Path::new(&file_path)).await?);
            }
        }

        Ok(Some(matched))
    }
}

static PORTER_DATABASE: OnceCell<PorterDatabase> = OnceCell::const_new();
