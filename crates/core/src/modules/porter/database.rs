use sqlx::{query, sqlite::SqlitePool};
use tokio::sync::OnceCell;

use crate::{
    moderator::{Entries, EntryInput, is_entry_supported},
    porter::{
        Metadata, Porter as _,
        js::{JsPorter, get},
    },
    prelude::*,
};

#[derive(Debug, Clone)]
pub struct PorterEntriesRecord {
    pub(crate) identifier: String,
    pub(crate) version: String,
    pub(crate) entries: Entries,
}

#[derive(Debug, Clone)]
pub struct PorterDatabase {
    pub(crate) pool: SqlitePool,
}

impl PorterDatabase {
    pub async fn global() -> Result<&'static Self> {
        PORTER_DATABASE.get_or_try_init(Self::init).await
    }

    pub async fn init() -> Result<Self> {
        let exe_path =
            std::env::current_exe().context("Failed to locate current executable path")?;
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

        self.add_column_if_missing(
            "porter_metadata",
            "entries_json",
            "TEXT NOT NULL DEFAULT '{}'",
        )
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

        let porter = JsPorter::get_from_id(file_name).await?;
        let metadata = get::metadata(&porter).await?;
        let entries = get::entries(&porter).await?;
        let entries_json = serde_json::to_string(&entries)?;

        let existing: Option<(String, i64)> =
            query("SELECT identifier, last_modified FROM porter_metadata WHERE identifier = ?")
                .bind(&metadata.identifier)
                .fetch_optional(&self.pool)
                .await?
                .map(|row| (row.get::<String, _>(0), row.get::<i64, _>(1)));

        if let Some((_, stored_modified)) = existing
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
        .bind(&metadata.identifier)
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

    pub async fn get_metadata(&self, identifier: &str) -> Result<Option<Metadata>> {
        use sqlx::Row as _;

        let row: Option<(String, String, Option<String>, String, String, String)> = query(
            "SELECT identifier, name, icon, version, author, description FROM porter_metadata WHERE identifier = ?",
        )
        .bind(identifier)
        .fetch_optional(&self.pool)
        .await?
        .map(|row| {
            (
                row.get::<String, _>(0),
                row.get::<String, _>(1),
                row.get::<Option<String>, _>(2),
                row.get::<String, _>(3),
                row.get::<String, _>(4),
                row.get::<String, _>(5),
            )
        });

        Ok(row.map(
            |(identifier, name, icon, version, author, description)| Metadata {
                identifier,
                name,
                icon,
                version,
                author,
                description,
            },
        ))
    }

    pub async fn get_all_metadata(&self) -> Result<Vec<Metadata>> {
        use sqlx::Row as _;

        let rows: Vec<(String, String, Option<String>, String, String, String)> = query(
            "SELECT identifier, name, icon, version, author, description FROM porter_metadata",
        )
        .fetch_all(&self.pool)
        .await?
        .into_iter()
        .map(|row| {
            (
                row.get::<String, _>(0),
                row.get::<String, _>(1),
                row.get::<Option<String>, _>(2),
                row.get::<String, _>(3),
                row.get::<String, _>(4),
                row.get::<String, _>(5),
            )
        })
        .collect();

        Ok(rows
            .into_iter()
            .map(
                |(identifier, name, icon, version, author, description)| Metadata {
                    identifier,
                    name,
                    icon,
                    version,
                    author,
                    description,
                },
            )
            .collect())
    }

    pub async fn get_entries(&self, identifier: &str) -> Result<Option<Entries>> {
        use sqlx::Row as _;

        let entries_json: Option<String> =
            query("SELECT entries_json FROM porter_metadata WHERE identifier = ?")
                .bind(identifier)
                .fetch_optional(&self.pool)
                .await?
                .map(|row| row.get::<String, _>(0));

        entries_json
            .map(|value| serde_json::from_str::<Entries>(&value).map_err(Into::into))
            .transpose()
    }

    pub async fn get_matching_porters(
        &self,
        entry_input: &EntryInput,
    ) -> Result<Vec<PorterEntriesRecord>> {
        use sqlx::Row as _;

        let rows = query("SELECT identifier, version, entries_json FROM porter_metadata")
            .fetch_all(&self.pool)
            .await?;
        let mut matched = Vec::new();

        for row in rows {
            let identifier: String = row.get(0);
            let version: String = row.get(1);
            let entries_json: String = row.get(2);
            let entries: Entries = serde_json::from_str(&entries_json)?;

            if is_entry_supported(&entries, entry_input) {
                matched.push(PorterEntriesRecord {
                    identifier,
                    version,
                    entries,
                });
            }
        }

        Ok(matched)
    }
}

static PORTER_DATABASE: OnceCell<PorterDatabase> = OnceCell::const_new();
