use sqlx::{
    FromRow, Row as _, query, query_as,
    sqlite::{SqlitePool, SqliteRow},
};
use tokio::sync::OnceCell;

use crate::{
    ext::Ext as _,
    input::{InputValue, Inputs, is_input_supported},
    prelude::*,
    source::{Manifest, Source},
};

#[derive(Debug)]
pub struct SourceDatabase {
    pub(crate) pool: SqlitePool,
}

impl<'r> FromRow<'r, SqliteRow> for Manifest {
    fn from_row(row: &'r SqliteRow) -> sqlx::Result<Self> {
        Ok(Self {
            identifier: row.try_get("identifier")?,
            name: row.try_get("name")?,
            icon: row.try_get("icon")?,
            version: row.try_get("version")?,
            author: row.try_get("author")?,
            description: row.try_get("description")?,
            inputs: serde_json::from_str(row.try_get("inputs")?)
                .map_err(|error| sqlx::Error::Decode(Box::new(error)))?,
        })
    }
}

impl SourceDatabase {
    #[tracing::instrument(err)]
    pub async fn global() -> Result<&'static Self> {
        SOURCE_DATABASE.get_or_try_init(Self::init).await
    }

    #[tracing::instrument(err)]
    pub async fn init() -> Result<Self> {
        let exe_path = std::env::current_exe()?;
        let exe_dir = exe_path
            .parent()
            .map(Path::to_path_buf)
            .ok_code(CoreError::ExecutableDirectoryUnavailable)?;
        let db_path = exe_dir.join("source_index.db");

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
            CREATE TABLE IF NOT EXISTS source_manifest (
                identifier TEXT PRIMARY KEY NOT NULL,
                name TEXT NOT NULL,
                icon TEXT,
                version TEXT NOT NULL,
                author TEXT NOT NULL,
                description TEXT NOT NULL,
                inputs TEXT NOT NULL DEFAULT '{}',
                source_file_path TEXT NOT NULL
            )
            ",
        )
        .execute(&self.pool)
        .await?;

        self.add_column_if_missing().await?;

        Ok(())
    }

    async fn add_column_if_missing(&self) -> Result<()> {
        let rows = query("PRAGMA table_info(source_manifest)")
            .fetch_all(&self.pool)
            .await?;
        let has_column = rows
            .iter()
            .any(|row| row.get::<String, _>("name").eq_ignore_ascii_case("inputs"));

        if !has_column {
            query("ALTER TABLE source_manifest ADD COLUMN inputs TEXT NOT NULL DEFAULT '{}'")
                .execute(&self.pool)
                .await?;
        }

        Ok(())
    }

    #[tracing::instrument(skip(self), err)]
    pub async fn index_sources(&self) -> Result<()> {
        let sources_path = Source::resolve_dir()?;
        if !sources_path.exists() {
            return Ok(());
        }

        let inputs = std::fs::read_dir(&sources_path)?;

        for input in inputs {
            let input = input?;
            let path = input.path();

            if path.extension().and_then(|s| s.to_str()) == Some("ts") {
                self.index_source(&path).await?;
            }
        }

        Ok(())
    }

    async fn index_source(&self, source_file_path: &Path) -> Result<()> {
        let file_path_str = source_file_path
            .to_str()
            .ok_code(CoreError::InvalidUtf8Path)?;

        let source = Source::from_path(source_file_path).await?;
        let manifest = source.manifest;
        let identifier = &manifest.identifier;
        let inputs = serde_json::to_string(&manifest.inputs)?;

        query(
            "
            INSERT INTO source_manifest (
                identifier,
                name,
                icon,
                version,
                author,
                description,
                inputs,
                source_file_path
            )
            VALUES (?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(identifier) DO UPDATE SET
                name = excluded.name,
                icon = excluded.icon,
                version = excluded.version,
                author = excluded.author,
                description = excluded.description,
                inputs = excluded.inputs,
                source_file_path = excluded.source_file_path
            ",
        )
        .bind(identifier)
        .bind(&manifest.name)
        .bind(&manifest.icon)
        .bind(&manifest.version)
        .bind(&manifest.author)
        .bind(&manifest.description)
        .bind(inputs)
        .bind(file_path_str)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    #[tracing::instrument(skip(self), err)]
    pub async fn get_manifest(&self, identifier: &str) -> Result<Option<Manifest>> {
        query_as::<_, Manifest>(
            "SELECT identifier, name, icon, version, author, description, inputs FROM source_manifest WHERE identifier = ?",
        )
        .bind(identifier)
        .fetch_optional(&self.pool)
        .await
        .unknown()
    }

    #[tracing::instrument(skip(self), err)]
    pub async fn get_all_manifests(&self) -> Result<Vec<Manifest>> {
        query_as::<_, Manifest>(
            "SELECT identifier, name, icon, version, author, description, inputs FROM source_manifest",
        )
        .fetch_all(&self.pool)
        .await
        .unknown()
    }

    #[tracing::instrument(skip(self), err)]
    pub async fn get_inputs(&self, identifier: &str) -> Result<Option<Inputs>> {
        query_as::<_, (String,)>("SELECT inputs FROM source_manifest WHERE identifier = ?")
            .bind(identifier)
            .fetch_optional(&self.pool)
            .await?
            .map(|(inputs,)| serde_json::from_str::<Inputs>(&inputs).unknown())
            .transpose()
    }

    #[tracing::instrument(skip(self, input_value), err)]
    pub async fn get_matching_sources(
        &self,
        input_value: &InputValue,
    ) -> Result<Option<Vec<Source>>> {
        let rows =
            query_as::<_, (String, String)>("SELECT inputs, source_file_path FROM source_manifest")
                .fetch_all(&self.pool)
                .await?;
        let mut matched = Vec::new();

        for (inputs, source_file_path) in rows {
            let Ok(inputs) = serde_json::from_str::<Inputs>(&inputs) else {
                continue;
            };

            if is_input_supported(&inputs, input_value) {
                matched.push(Source::from_path(Path::new(&source_file_path)).await?);
            }
        }

        Ok(Some(matched))
    }
}

static SOURCE_DATABASE: OnceCell<SourceDatabase> = OnceCell::const_new();
