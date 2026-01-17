pub mod js;

use async_trait::async_trait;
use sqlx::{query, sqlite::SqlitePool};

use crate::{
    prelude::*,
    transaction::{self, InverseTask, Task, TaskOrInverse},
};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Copy)]
#[serde(rename_all = "snake_case")]
pub enum OperationType {
    Install,
    Uninstall,
    Update,
    Modify,
    Reintegrate,
    Repair,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub struct InstallOperation {
    pub tasks: Vec<Task>,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub struct RequiredOperation {
    pub deriving: bool,
    pub tasks: Vec<Task>,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub struct OptionalOperation {
    pub enabled: bool,
    pub deriving: bool,
    pub tasks: Vec<Task>,
}

#[async_trait]
pub trait PorterProvider {
    fn install(&self) -> InstallOperation;
    fn uninstall(&self) -> RequiredOperation {
        RequiredOperation {
            deriving: true,
            tasks: Vec::new(),
        }
    }
    fn update(&self, _old_source: &(dyn PorterProvider + Send + Sync)) -> OptionalOperation {
        OptionalOperation {
            enabled: true,
            deriving: true,
            tasks: Vec::new(),
        }
    }
    fn modify(&self, _old_source: &(dyn PorterProvider + Send + Sync)) -> OptionalOperation {
        OptionalOperation {
            enabled: true,
            deriving: true,
            tasks: Vec::new(),
        }
    }
    fn reintegrate(&self) -> OptionalOperation {
        OptionalOperation {
            enabled: true,
            deriving: true,
            tasks: Vec::new(),
        }
    }
    fn repair(&self) -> OptionalOperation {
        OptionalOperation {
            enabled: true,
            deriving: true,
            tasks: Vec::new(),
        }
    }

    async fn execute(
        &self,
        operation_type: OperationType,
        old_source: Option<&(dyn PorterProvider + Send + Sync)>,
        tx: OptionalSender<u32>,
    ) -> Result<()> {
        let tasks: Vec<TaskOrInverse> = match operation_type {
            OperationType::Install => self.install().tasks.into_iter().map(Into::into).collect(),
            OperationType::Uninstall => {
                let operation = self.uninstall();
                let mut tasks: Vec<TaskOrInverse> =
                    operation.tasks.into_iter().map(Into::into).collect();
                if operation.deriving {
                    let mut install_tasks = self.install().tasks;
                    install_tasks.reverse();
                    tasks.extend(
                        install_tasks
                            .into_iter()
                            .map(|task| TaskOrInverse::Inverse(InverseTask::new(task))),
                    );
                }
                tasks
            }
            OperationType::Update => {
                let old_source = old_source.context("Update requires old source")?;
                let operation = self.update(old_source);
                if operation.enabled {
                    let mut tasks: Vec<TaskOrInverse> =
                        operation.tasks.into_iter().map(Into::into).collect();
                    if operation.deriving {
                        let mut old_install_tasks = old_source.install().tasks;
                        old_install_tasks.reverse();
                        tasks.extend(
                            old_install_tasks
                                .into_iter()
                                .map(|task| TaskOrInverse::Inverse(InverseTask::new(task))),
                        );
                        tasks.extend(self.install().tasks.into_iter().map(Into::into));
                    }
                    tasks
                } else {
                    return Ok(());
                }
            }
            OperationType::Modify => {
                let old_source = old_source.context("Modify requires old source")?;
                let operation = self.modify(old_source);
                if operation.enabled {
                    let mut tasks: Vec<TaskOrInverse> =
                        operation.tasks.into_iter().map(Into::into).collect();
                    if operation.deriving {
                        let mut old_install_tasks = old_source.install().tasks;
                        old_install_tasks.reverse();
                        tasks.extend(
                            old_install_tasks
                                .into_iter()
                                .map(|task| TaskOrInverse::Inverse(InverseTask::new(task))),
                        );
                        tasks.extend(self.install().tasks.into_iter().map(Into::into));
                    }
                    tasks
                } else {
                    return Ok(());
                }
            }
            OperationType::Reintegrate => {
                let operation = self.reintegrate();
                if operation.enabled {
                    let mut tasks: Vec<TaskOrInverse> =
                        operation.tasks.into_iter().map(Into::into).collect();
                    if operation.deriving {
                        let mut install_tasks = self.install().tasks;
                        install_tasks.reverse();
                        tasks.extend(
                            install_tasks
                                .into_iter()
                                .map(|task| TaskOrInverse::Inverse(InverseTask::new(task))),
                        );
                        tasks.extend(self.install().tasks.into_iter().map(Into::into));
                    }
                    tasks
                } else {
                    return Ok(());
                }
            }
            OperationType::Repair => {
                let operation = self.repair();
                if operation.enabled {
                    let mut tasks: Vec<TaskOrInverse> =
                        operation.tasks.into_iter().map(Into::into).collect();
                    if operation.deriving {
                        let mut install_tasks = self.install().tasks;
                        install_tasks.reverse();
                        tasks.extend(
                            install_tasks
                                .into_iter()
                                .map(|task| TaskOrInverse::Inverse(InverseTask::new(task))),
                        );
                        tasks.extend(self.install().tasks.into_iter().map(Into::into));
                    }
                    tasks
                } else {
                    return Ok(());
                }
            }
        };

        let mut transaction = transaction::Transaction::new(tasks, tx)?;
        transaction.execute().await
    }
}

#[derive(Debug, Clone)]
pub struct PorterDatabase {
    pub pool: SqlitePool,
}

impl PorterDatabase {
    pub async fn init(db_path: &str) -> Result<Self> {
        if let Some(parent) = Path::new(db_path).parent() {
            std::fs::create_dir_all(parent)?;
        }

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

        let script = std::fs::read_to_string(file_path)?;
        let metadata = js::runtime::extract_metadata(&script)?;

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

    pub async fn get_metadata(&self, name: &str) -> Result<Option<js::Metadata>> {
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
            row.map(|(name, icon, version, author, description)| js::Metadata {
                name,
                icon,
                version,
                author,
                description,
            }),
        )
    }

    pub async fn get_all_metadata(&self) -> Result<Vec<js::Metadata>> {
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
            .map(|(name, icon, version, author, description)| js::Metadata {
                name,
                icon,
                version,
                author,
                description,
            })
            .collect())
    }
}
