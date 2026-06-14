use sqlx::{
    FromRow, Row as _, query, query_as,
    sqlite::{SqlitePool, SqliteRow},
};
use tokio::sync::OnceCell;

use crate::{
    entry::{Entries, EntryInput, is_entry_supported},
    porter::{InstallManifest, Manifest, Porter},
    prelude::*,
};

#[derive(Debug)]
pub struct PorterDatabase {
    pub(crate) pool: SqlitePool,
}

impl<'r> FromRow<'r, SqliteRow> for Manifest {
    fn from_row(row: &'r SqliteRow) -> sqlx::Result<Self> {
        let install_entries: String = row.try_get("install_entries")?;
        let entries = serde_json::from_str(&install_entries)
            .map_err(|error| sqlx::Error::Decode(Box::new(error)))?;

        Ok(Self {
            identifier: row.try_get("identifier")?,
            name: row.try_get("name")?,
            icon: row.try_get("icon")?,
            version: row.try_get("version")?,
            author: row.try_get("author")?,
            description: row.try_get("description")?,
            install: InstallManifest { entries },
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
            .ok_code(CoreError::ExecutableDirectoryUnavailable)?;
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
                install_entries TEXT NOT NULL DEFAULT '{}',
                source_file_path TEXT NOT NULL,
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
                .eq_ignore_ascii_case("install_entries")
        });

        if !has_column {
            query(
                "ALTER TABLE porter_metadata ADD COLUMN install_entries TEXT NOT NULL DEFAULT '{}'",
            )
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

    async fn index_porter(&self, source_file_path: &Path) -> Result<()> {
        let file_path_str = source_file_path
            .to_str()
            .ok_code(CoreError::InvalidUtf8Path)?;

        let porter = Porter::from_path(source_file_path).await?;
        let manifest = porter.manifest;
        let identifier = &manifest.identifier;
        let install_entries = serde_json::to_string(&manifest.install.entries)?;

        query(
            "
            INSERT INTO porter_metadata (
                identifier,
                name,
                icon,
                version,
                author,
                description,
                install_entries,
                source_file_path
            )
            VALUES (?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(identifier) DO UPDATE SET
                name = excluded.name,
                icon = excluded.icon,
                version = excluded.version,
                author = excluded.author,
                description = excluded.description,
                install_entries = excluded.install_entries,
                source_file_path = excluded.source_file_path
            ",
        )
        .bind(identifier)
        .bind(&manifest.name)
        .bind(&manifest.icon)
        .bind(&manifest.version)
        .bind(&manifest.author)
        .bind(&manifest.description)
        .bind(install_entries)
        .bind(file_path_str)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    #[tracing::instrument(skip(self), err)]
    pub async fn get_manifest(&self, identifier: &str) -> Result<Option<Manifest>> {
        query_as::<_, Manifest>(
            "SELECT identifier, name, icon, version, author, description, install_entries FROM porter_metadata WHERE identifier = ?",
        )
        .bind(identifier)
        .fetch_optional(&self.pool)
        .await
        .unknown()
    }

    #[tracing::instrument(skip(self), err)]
    pub async fn get_all_manifests(&self) -> Result<Vec<Manifest>> {
        query_as::<_, Manifest>(
            "SELECT identifier, name, icon, version, author, description, install_entries FROM porter_metadata",
        )
        .fetch_all(&self.pool)
        .await
        .unknown()
    }

    #[tracing::instrument(skip(self), err)]
    pub async fn get_install_entries(&self, identifier: &str) -> Result<Option<Entries>> {
        query_as::<_, (String,)>("SELECT install_entries FROM porter_metadata WHERE identifier = ?")
            .bind(identifier)
            .fetch_optional(&self.pool)
            .await?
            .map(|(install_entries,)| serde_json::from_str::<Entries>(&install_entries).unknown())
            .transpose()
    }

    #[tracing::instrument(skip(self, entry_input), err)]
    pub async fn get_matching_porters(
        &self,
        entry_input: &EntryInput,
    ) -> Result<Option<Vec<Porter>>> {
        let rows = query_as::<_, (String, String)>(
            "SELECT install_entries, source_file_path FROM porter_metadata",
        )
        .fetch_all(&self.pool)
        .await?;
        let mut matched = Vec::new();

        for (install_entries, source_file_path) in rows {
            let Ok(entries) = serde_json::from_str::<Entries>(&install_entries) else {
                continue;
            };

            if is_entry_supported(&entries, entry_input) {
                matched.push(Porter::from_path(Path::new(&source_file_path)).await?);
            }
        }

        Ok(Some(matched))
    }
}

static PORTER_DATABASE: OnceCell<PorterDatabase> = OnceCell::const_new();
