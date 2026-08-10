use crate::{
    instance::{Instance, SimpleInstance},
    prelude::*,
};
use serde::de::DeserializeOwned;
use sqlx::{
    FromRow, Row as _, query, query_as,
    sqlite::{SqlitePool, SqliteRow},
};
use tokio::sync::OnceCell;

#[derive(Debug)]
pub struct InstanceDatabase {
    pub(crate) pool: SqlitePool,
}

impl<'r> FromRow<'r, SqliteRow> for Instance {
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
            author: row.try_get("publisher")?,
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

impl InstanceDatabase {
    #[tracing::instrument(err)]
    pub async fn global() -> Result<&'static Self> {
        INSTANCE_DATABASE.get_or_try_init(Self::init).await
    }

    #[tracing::instrument(err)]
    pub async fn init() -> Result<Self> {
        let exe_path = std::env::current_exe()?;
        let exe_dir = exe_path
            .parent()
            .map(Path::to_path_buf)
            .ok_code(Error::ExecutableDirectoryUnavailable)?;
        let db_path = exe_dir.join("instance_index.db");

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
            CREATE TABLE IF NOT EXISTS instances (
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

    #[tracing::instrument(skip(self, instance), err)]
    pub(crate) async fn upsert(&self, instance: &Instance) -> Result<()> {
        let entry_points_json = serde_json::to_string(&instance.entry_points)?;
        let forward_tasks_json = serde_json::to_string(&instance.forward_tasks)?;
        let inverse_tasks_json = serde_json::to_string(&instance.inverse_tasks)?;

        query(
            "
            INSERT INTO instances (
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
        .bind(instance.id)
        .bind(&instance.created_at)
        .bind(&instance.updated_at)
        .bind(&instance.last_checked_at)
        .bind(&instance.name)
        .bind(&instance.icon)
        .bind(&instance.author)
        .bind(&instance.version)
        .bind(&instance.porter_identifier)
        .bind(&instance.porter_version)
        .bind(entry_points_json)
        .bind(forward_tasks_json)
        .bind(inverse_tasks_json)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    #[tracing::instrument(skip(self), err)]
    pub(crate) async fn get(&self, instance_id: &str) -> Result<Option<Instance>> {
        query_as::<_, Instance>("SELECT id, created_at, updated_at, last_checked_at, name, icon, publisher, version, porter_identifier, porter_version, entry_points_json, forward_tasks_json, inverse_tasks_json FROM instances WHERE id = ?")
            .bind(instance_id)
            .fetch_optional(&self.pool)
            .await
            .unknown()
    }

    #[tracing::instrument(skip(self), err)]
    pub async fn list(&self) -> Result<Vec<Instance>> {
        query_as::<_, Instance>("SELECT id, created_at, updated_at, last_checked_at, name, icon, publisher, version, porter_identifier, porter_version, entry_points_json, forward_tasks_json, inverse_tasks_json FROM instances")
            .fetch_all(&self.pool)
            .await
            .unknown()
    }

    #[tracing::instrument(skip(self), err)]
    pub(crate) async fn list_by_porter(&self, porter_identifier: &str) -> Result<Vec<Instance>> {
        query_as::<_, Instance>(
            "SELECT id, created_at, updated_at, last_checked_at, name, icon, publisher, version, porter_identifier, porter_version, entry_points_json, forward_tasks_json, inverse_tasks_json FROM instances WHERE porter_identifier = ?",
        )
            .bind(porter_identifier)
            .fetch_all(&self.pool)
            .await
            .unknown()
    }

    #[tracing::instrument(skip(self, simple_instance), err)]
    pub(crate) async fn apply_simple_instance(
        &self,
        instance_id: Uuid,
        simple_instance: SimpleInstance,
    ) -> Result<()> {
        if let Some(mut instance) = self.get(&instance_id.to_string()).await? {
            instance.name = simple_instance.name;
            instance.icon = simple_instance.icon;
            instance.author = simple_instance.author;
            instance.version = simple_instance.version;
            instance.entry_points = simple_instance.entry_points;
            instance.refresh();
            self.upsert(&instance).await?;
        }

        Ok(())
    }

    #[tracing::instrument(skip(self), err)]
    pub(crate) async fn remove(&self, instance_id: Uuid) -> Result<bool> {
        let result = query("DELETE FROM instances WHERE id = ?")
            .bind(instance_id)
            .execute(&self.pool)
            .await?;
        Ok(result.rows_affected() > 0)
    }
}

static INSTANCE_DATABASE: OnceCell<InstanceDatabase> = OnceCell::const_new();
