use serde::de::DeserializeOwned;
use sqlx::{
    FromRow, Row as _, query, query_as,
    sqlite::{SqlitePool, SqliteRow},
};
use tokio::sync::OnceCell;

use crate::{app::App, prelude::*};

#[derive(Debug)]
pub struct AppDatabase {
    pub(crate) pool: SqlitePool,
}

impl<'r> FromRow<'r, SqliteRow> for App {
    fn from_row(row: &'r SqliteRow) -> sqlx::Result<Self> {
        let entry_points_json: String = row.try_get("entry_points_json")?;
        let forward_tasks_json: String = row.try_get("forward_tasks_json")?;
        let inverse_tasks_json: String = row.try_get("inverse_tasks_json")?;

        Ok(Self {
            id: row.try_get("id")?,
            created_at: row.try_get("created_at")?,
            updated_at: row.try_get("updated_at")?,
            last_checked_at: row.try_get("last_checked_at")?,
            name: row.try_get("name")?,
            icon: row.try_get("icon")?,
            publisher: row.try_get("publisher")?,
            version: row.try_get("version")?,
            porter_identifier: row.try_get("porter_identifier")?,
            porter_version: row.try_get("porter_version")?,
            entry_points: decode_json_column("entry_points_json", &entry_points_json)?,
            forward_tasks: decode_json_column("forward_tasks_json", &forward_tasks_json)?,
            inverse_tasks: decode_json_column("inverse_tasks_json", &inverse_tasks_json)?,
        })
    }
}

fn decode_json_column<T>(column: &str, value: &str) -> sqlx::Result<T>
where
    T: DeserializeOwned,
{
    serde_json::from_str(value).map_err(|source| sqlx::Error::ColumnDecode {
        index: column.to_owned(),
        source: Box::new(source),
    })
}

impl AppDatabase {
    #[tracing::instrument(err)]
    pub async fn global() -> Result<&'static Self> {
        APP_DATABASE.get_or_try_init(Self::init).await
    }

    #[tracing::instrument(err)]
    pub async fn init() -> Result<Self> {
        let exe_path = std::env::current_exe()?;
        let exe_dir = exe_path
            .parent()
            .map(Path::to_path_buf)
            .ok_or(CoreError::ExecutableDirectoryUnavailable)?;
        let db_path = exe_dir.join("app_data.db");

        let options = sqlx::sqlite::SqliteConnectOptions::new()
            .filename(db_path)
            .create_if_missing(true);
        let pool = SqlitePool::connect_with(options).await?;

        let db = Self { pool };
        db.create_tables().await?;
        Ok(db)
    }

    async fn create_tables(&self) -> Result<()> {
        query(
            "
            CREATE TABLE IF NOT EXISTS apps (
                id TEXT PRIMARY KEY NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                last_checked_at TEXT NOT NULL,
                name TEXT NOT NULL,
                icon TEXT,
                publisher TEXT,
                version TEXT,
                porter_identifier TEXT NOT NULL,
                porter_version TEXT NOT NULL,
                entry_points_json TEXT NOT NULL,
                forward_tasks_json TEXT NOT NULL,
                inverse_tasks_json TEXT NOT NULL
            )
            ",
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    #[tracing::instrument(skip(self, app), err)]
    pub(crate) async fn upsert_app(&self, app: &App) -> Result<()> {
        let entry_points_json = serde_json::to_string(&app.entry_points)?;
        let forward_tasks_json = serde_json::to_string(&app.forward_tasks)?;
        let inverse_tasks_json = serde_json::to_string(&app.inverse_tasks)?;

        query(
            "
            INSERT INTO apps (
                id,
                created_at,
                updated_at,
                last_checked_at,
                name,
                icon,
                publisher,
                version,
                porter_identifier,
                porter_version,
                entry_points_json,
                forward_tasks_json,
                inverse_tasks_json
            )
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(id) DO UPDATE SET
                created_at = excluded.created_at,
                updated_at = excluded.updated_at,
                last_checked_at = excluded.last_checked_at,
                name = excluded.name,
                icon = excluded.icon,
                publisher = excluded.publisher,
                version = excluded.version,
                porter_identifier = excluded.porter_identifier,
                porter_version = excluded.porter_version,
                entry_points_json = excluded.entry_points_json,
                forward_tasks_json = excluded.forward_tasks_json,
                inverse_tasks_json = excluded.inverse_tasks_json
            ",
        )
        .bind(&app.id)
        .bind(&app.created_at)
        .bind(&app.updated_at)
        .bind(&app.last_checked_at)
        .bind(&app.name)
        .bind(&app.icon)
        .bind(&app.publisher)
        .bind(&app.version)
        .bind(&app.porter_identifier)
        .bind(&app.porter_version)
        .bind(entry_points_json)
        .bind(forward_tasks_json)
        .bind(inverse_tasks_json)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    #[tracing::instrument(skip(self), err)]
    pub(crate) async fn get_app(&self, app_id: &str) -> Result<Option<App>> {
        query_as::<_, App>("SELECT id, created_at, updated_at, last_checked_at, name, icon, publisher, version, porter_identifier, porter_version, entry_points_json, forward_tasks_json, inverse_tasks_json FROM apps WHERE id = ?")
            .bind(app_id)
            .fetch_optional(&self.pool)
            .await
            .map_err(Into::into)
    }

    #[tracing::instrument(skip(self), err)]
    pub async fn list_apps(&self) -> Result<Vec<App>> {
        query_as::<_, App>("SELECT id, created_at, updated_at, last_checked_at, name, icon, publisher, version, porter_identifier, porter_version, entry_points_json, forward_tasks_json, inverse_tasks_json FROM apps")
            .fetch_all(&self.pool)
            .await
            .map_err(Into::into)
    }

    #[tracing::instrument(skip(self), err)]
    pub(crate) async fn list_apps_by_porter(&self, porter_identifier: &str) -> Result<Vec<App>> {
        query_as::<_, App>(
            "SELECT id, created_at, updated_at, last_checked_at, name, icon, publisher, version, porter_identifier, porter_version, entry_points_json, forward_tasks_json, inverse_tasks_json FROM apps WHERE porter_identifier = ?",
        )
            .bind(porter_identifier)
            .fetch_all(&self.pool)
            .await
            .map_err(Into::into)
    }

    #[tracing::instrument(skip(self), err)]
    pub(crate) async fn delete_app(&self, app_id: &str) -> Result<bool> {
        let result = query("DELETE FROM apps WHERE id = ?")
            .bind(app_id)
            .execute(&self.pool)
            .await?;
        Ok(result.rows_affected() > 0)
    }
}

static APP_DATABASE: OnceCell<AppDatabase> = OnceCell::const_new();
