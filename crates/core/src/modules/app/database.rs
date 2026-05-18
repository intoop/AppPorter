use sqlx::{Row as _, query, sqlite::SqlitePool};
use tokio::sync::OnceCell;

use crate::{app::App, prelude::*};

#[derive(Debug)]
pub struct AppDatabase {
    pub(crate) pool: SqlitePool,
}

impl AppDatabase {
    pub async fn global() -> Result<&'static Self> {
        APP_DATABASE.get_or_try_init(Self::init).await
    }

    pub async fn init() -> Result<Self> {
        let exe_path =
            std::env::current_exe().context("Failed to locate current executable path")?;
        let exe_dir = exe_path
            .parent()
            .map(Path::to_path_buf)
            .context("Failed to get executable directory")?;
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

    pub(crate) async fn get_app(&self, app_id: &str) -> Result<Option<App>> {
        query("SELECT id, created_at, updated_at, last_checked_at, name, icon, publisher, version, porter_identifier, porter_version, entry_points_json, forward_tasks_json, inverse_tasks_json FROM apps WHERE id = ?")
            .bind(app_id)
            .fetch_optional(&self.pool)
            .await?
            .map(|row| Self::decode_app_row(&row))
            .transpose()
    }

    pub async fn list_apps(&self) -> Result<Vec<App>> {
        query("SELECT id, created_at, updated_at, last_checked_at, name, icon, publisher, version, porter_identifier, porter_version, entry_points_json, forward_tasks_json, inverse_tasks_json FROM apps")
            .fetch_all(&self.pool)
            .await?
            .iter()
            .map(Self::decode_app_row)
            .collect()
    }

    pub(crate) async fn list_apps_by_porter(&self, porter_identifier: &str) -> Result<Vec<App>> {
        query("SELECT id, created_at, updated_at, last_checked_at, name, icon, publisher, version, porter_identifier, porter_version, entry_points_json, forward_tasks_json, inverse_tasks_json FROM apps WHERE porter_identifier = ?")
            .bind(porter_identifier)
            .fetch_all(&self.pool)
            .await?
            .iter()
            .map(Self::decode_app_row)
            .collect()
    }

    pub(crate) async fn delete_app(&self, app_id: &str) -> Result<bool> {
        let result = query("DELETE FROM apps WHERE id = ?")
            .bind(app_id)
            .execute(&self.pool)
            .await?;
        Ok(result.rows_affected() > 0)
    }

    fn decode_app_row(row: &sqlx::sqlite::SqliteRow) -> Result<App> {
        let entry_points_json: String = row.get(10);
        let forward_tasks_json: String = row.get(11);
        let inverse_tasks_json: String = row.get(12);

        let entry_points = serde_json::from_str(&entry_points_json).with_context(|| {
            format!(
                "Failed to parse entry_points_json for app {}",
                row.get::<String, _>(0)
            )
        })?;
        let forward_tasks = serde_json::from_str(&forward_tasks_json).with_context(|| {
            format!(
                "Failed to parse forward_tasks_json for app {}",
                row.get::<String, _>(0)
            )
        })?;
        let inverse_tasks = serde_json::from_str(&inverse_tasks_json).with_context(|| {
            format!(
                "Failed to parse inverse_tasks_json for app {}",
                row.get::<String, _>(0)
            )
        })?;

        Ok(App {
            id: row.get(0),
            created_at: row.get(1),
            updated_at: row.get(2),
            last_checked_at: row.get(3),
            name: row.get(4),
            icon: row.get(5),
            publisher: row.get(6),
            version: row.get(7),
            porter_identifier: row.get(8),
            porter_version: row.get(9),
            entry_points,
            forward_tasks,
            inverse_tasks,
        })
    }
}

static APP_DATABASE: OnceCell<AppDatabase> = OnceCell::const_new();
