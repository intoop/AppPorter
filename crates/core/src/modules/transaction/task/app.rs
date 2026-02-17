use appporter_utils::id;
use async_trait::async_trait;

use super::{
    Forward, ForwardHandle, Inverse, InverseHandle, TaskCommit, TaskPrepare, TaskRollback,
};
use crate::{
    library::{
        app::{App as LibraryApp, AppValidationStatus},
        database::AppDatabase,
    },
    prelude::*,
    transaction::task::{Task as TransactionTask, TaskHandle, TaskMode},
};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum App<M: TaskMode> {
    #[serde(rename = "app.create")]
    Create(AppCreate<M>),
    #[serde(rename = "app.remove")]
    Remove(AppRemove<M>),
    #[serde(rename = "app.modify")]
    Modify(AppModify<M>),
}

#[async_trait]
impl TaskPrepare<Forward> for App<Forward> {
    async fn prepare(&self) -> Result<TaskHandle<Forward>> {
        match self {
            App::Create(task) => task.prepare().await,
            App::Remove(task) => task.prepare().await,
            App::Modify(task) => task.prepare().await,
        }
    }
}

#[async_trait]
impl TaskPrepare<Inverse> for App<Inverse> {
    async fn prepare(&self) -> Result<TaskHandle<Inverse>> {
        match self {
            App::Create(task) => task.prepare().await,
            App::Remove(task) => task.prepare().await,
            App::Modify(task) => task.prepare().await,
        }
    }
}

#[async_trait]
impl TaskRollback<Forward> for App<Forward> {
    async fn get_rollback_task(&self) -> Result<super::Task<Inverse>> {
        match self {
            App::Create(task) => task.get_rollback_task().await,
            App::Remove(task) => task.get_rollback_task().await,
            App::Modify(task) => task.get_rollback_task().await,
        }
    }
}

#[async_trait]
impl TaskRollback<Inverse> for App<Inverse> {
    async fn get_rollback_task(&self) -> Result<super::Task<Forward>> {
        match self {
            App::Create(task) => task.get_rollback_task().await,
            App::Remove(task) => task.get_rollback_task().await,
            App::Modify(task) => task.get_rollback_task().await,
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub struct AppCreate<M: TaskMode> {
    #[serde(skip)]
    task_mode: std::marker::PhantomData<M>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    app_id: Option<String>,
    library_path: Vec<PathBuf>,
    name: String,
    icon: Option<String>,
    publisher: Option<String>,
    version: Option<String>,
    porter_id: String,
    porter_version: String,
    porter_author: String,
    forward_tasks: Vec<TransactionTask<Forward>>,
    inverse_tasks: Vec<TransactionTask<Inverse>>,
}

#[async_trait]
impl TaskRollback<Forward> for AppCreate<Forward> {
    async fn get_rollback_task(&self) -> Result<super::Task<Inverse>> {
        Ok(super::Task::App(App::Create(AppCreate {
            task_mode: std::marker::PhantomData,
            app_id: None,
            library_path: self.library_path.clone(),
            name: String::new(),
            icon: None,
            publisher: None,
            version: None,
            porter_id: String::new(),
            porter_version: String::new(),
            porter_author: String::new(),
            forward_tasks: Vec::new(),
            inverse_tasks: Vec::new(),
        })))
    }
}

#[async_trait]
impl TaskPrepare<Forward> for AppCreate<Forward> {
    async fn prepare(&self) -> Result<TaskHandle<Forward>> {
        let app_id = id::generate()?;
        let library_path = self.library_path.first().context("Library path is empty")?;

        let app_dir = library_path.join(&app_id);
        let manifest_path = app_dir.join("manifest.json");

        let app = LibraryApp {
            id: app_id.clone(),
            timestamp_add: chrono::Utc::now().to_rfc3339(),
            timestamp_update: chrono::Utc::now().to_rfc3339(),
            name: self.name.clone(),
            icon: self.icon.clone(),
            publisher: self.publisher.clone(),
            version: self.version.clone(),
            porter_id: self.porter_id.clone(),
            porter_version: self.porter_version.clone(),
            porter_author: self.porter_author.clone(),
            library_path: self.library_path.clone(),
            forward_tasks: self.forward_tasks.clone(),
            inverse_tasks: self.inverse_tasks.clone(),
            validation_status: AppValidationStatus::default(),
        };

        let manifest_content = serde_json::to_string_pretty(&app)?;

        Ok(ForwardHandle::AppCreate(AppCreateForwardHandle {
            app_dir,
            manifest_path,
            manifest_content,
        }))
    }
}

#[derive(Debug)]
pub struct AppCreateForwardHandle {
    app_dir: PathBuf,
    manifest_path: PathBuf,
    manifest_content: String,
}

#[async_trait]
impl TaskCommit<Forward> for AppCreateForwardHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        let app_dir = self.app_dir.clone();
        let manifest_path = self.manifest_path.clone();
        let manifest_content = self.manifest_content.clone();

        tokio::task::spawn_blocking(move || {
            std::fs::create_dir_all(&app_dir)
                .with_context(|| format!("Failed to create app directory {}", app_dir.display()))?;
            std::fs::write(&manifest_path, manifest_content)
                .with_context(|| format!("Failed to write manifest {}", manifest_path.display()))?;
            Ok::<_, anyhow::Error>(())
        })
        .await??;

        let db = AppDatabase::global().await?;
        db.index_app(&self.manifest_path).await?;

        Ok(())
    }
}

#[async_trait]
impl TaskRollback<Inverse> for AppCreate<Inverse> {
    async fn get_rollback_task(&self) -> Result<super::Task<Forward>> {
        Ok(super::Task::App(App::Create(AppCreate {
            task_mode: std::marker::PhantomData,
            app_id: self.app_id.clone(),
            library_path: self.library_path.clone(),
            name: self.name.clone(),
            icon: self.icon.clone(),
            publisher: self.publisher.clone(),
            version: self.version.clone(),
            porter_id: self.porter_id.clone(),
            porter_version: self.porter_version.clone(),
            porter_author: self.porter_author.clone(),
            forward_tasks: self.forward_tasks.clone(),
            inverse_tasks: self.inverse_tasks.clone(),
        })))
    }
}

#[async_trait]
impl TaskPrepare<Inverse> for AppCreate<Inverse> {
    async fn prepare(&self) -> Result<TaskHandle<Inverse>> {
        Ok(InverseHandle::AppCreate(AppCreateInverseHandle {
            app_id: self.app_id.clone(),
        }))
    }
}

#[derive(Debug)]
pub struct AppCreateInverseHandle {
    app_id: Option<String>,
}

#[async_trait]
impl TaskCommit<Inverse> for AppCreateInverseHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        if let Some(app_id) = &self.app_id {
            let db = AppDatabase::global().await?;
            if let Some(app) = db.get_app_info(app_id).await? {
                let manifest_path = app
                    .library_path
                    .first()
                    .context("Library path is empty")?
                    .join(app_id)
                    .join("manifest.json");

                let app_dir = manifest_path
                    .parent()
                    .context("Failed to get app directory")?;

                tokio::task::spawn_blocking({
                    let app_dir = app_dir.to_path_buf();
                    move || {
                        if app_dir.exists() {
                            std::fs::remove_dir_all(&app_dir).with_context(|| {
                                format!("Failed to remove app directory {}", app_dir.display())
                            })?;
                        }
                        Ok::<_, anyhow::Error>(())
                    }
                })
                .await??;
            }
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub struct AppRemove<M: TaskMode> {
    #[serde(skip)]
    task_mode: std::marker::PhantomData<M>,
    app_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    backup_app: Option<String>,
}

#[async_trait]
impl TaskRollback<Forward> for AppRemove<Forward> {
    async fn get_rollback_task(&self) -> Result<super::Task<Inverse>> {
        let db = AppDatabase::global().await?;
        let app = db
            .get_app_info(&self.app_id)
            .await?
            .context("App not found")?;

        let backup_app = serde_json::to_string(&app)?;

        Ok(super::Task::App(App::Remove(AppRemove {
            task_mode: std::marker::PhantomData,
            app_id: self.app_id.clone(),
            backup_app: Some(backup_app),
        })))
    }
}

#[async_trait]
impl TaskPrepare<Forward> for AppRemove<Forward> {
    async fn prepare(&self) -> Result<TaskHandle<Forward>> {
        let db = AppDatabase::global().await?;
        let app = db
            .get_app_info(&self.app_id)
            .await?
            .context("App not found")?;

        let manifest_path = app
            .library_path
            .first()
            .context("Library path is empty")?
            .join(&self.app_id)
            .join("manifest.json");

        let app_dir = manifest_path
            .parent()
            .context("Failed to get app directory")?
            .to_path_buf();

        Ok(ForwardHandle::AppRemove(AppRemoveForwardHandle { app_dir }))
    }
}

#[derive(Debug)]
pub struct AppRemoveForwardHandle {
    app_dir: PathBuf,
}

#[async_trait]
impl TaskCommit<Forward> for AppRemoveForwardHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        tokio::task::spawn_blocking({
            let app_dir = self.app_dir.clone();
            move || {
                if app_dir.exists() {
                    std::fs::remove_dir_all(&app_dir).with_context(|| {
                        format!("Failed to remove app directory {}", app_dir.display())
                    })?;
                }
                Ok::<_, anyhow::Error>(())
            }
        })
        .await??;

        Ok(())
    }
}

#[async_trait]
impl TaskRollback<Inverse> for AppRemove<Inverse> {
    async fn get_rollback_task(&self) -> Result<super::Task<Forward>> {
        Ok(super::Task::App(App::Remove(AppRemove {
            task_mode: std::marker::PhantomData,
            app_id: self.app_id.clone(),
            backup_app: None,
        })))
    }
}

#[async_trait]
impl TaskPrepare<Inverse> for AppRemove<Inverse> {
    async fn prepare(&self) -> Result<TaskHandle<Inverse>> {
        let backup_app = if let Some(backup_str) = &self.backup_app {
            Some(serde_json::from_str::<LibraryApp>(backup_str)?)
        } else {
            None
        };

        Ok(InverseHandle::AppRemove(AppRemoveInverseHandle { backup_app }))
    }
}

#[derive(Debug)]
pub struct AppRemoveInverseHandle {
    backup_app: Option<LibraryApp>,
}

#[async_trait]
impl TaskCommit<Inverse> for AppRemoveInverseHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        if let Some(app) = self.backup_app {
            let manifest_path = app
                .library_path
                .first()
                .context("Library path is empty")?
                .join(&app.id)
                .join("manifest.json");

            let app_dir = manifest_path
                .parent()
                .context("Failed to get app directory")?
                .to_path_buf();

            let manifest_content = serde_json::to_string_pretty(&app)?;

            tokio::task::spawn_blocking({
                let app_dir = app_dir.clone();
                let manifest_path = manifest_path.clone();
                move || {
                    std::fs::create_dir_all(&app_dir).with_context(|| {
                        format!("Failed to create app directory {}", app_dir.display())
                    })?;
                    std::fs::write(&manifest_path, manifest_content).with_context(|| {
                        format!("Failed to write manifest {}", manifest_path.display())
                    })?;
                    Ok::<_, anyhow::Error>(())
                }
            })
            .await??;

            let db = AppDatabase::global().await?;
            db.index_app(&manifest_path).await?;
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub struct AppModify<M: TaskMode> {
    #[serde(skip)]
    task_mode: std::marker::PhantomData<M>,
    app_id: String,
    library_path: Vec<PathBuf>,
    name: String,
    icon: Option<String>,
    publisher: Option<String>,
    version: Option<String>,
    porter_id: String,
    porter_version: String,
    porter_author: String,
    forward_tasks: Vec<TransactionTask<Forward>>,
    inverse_tasks: Vec<TransactionTask<Inverse>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    backup_app: Option<String>,
}

#[async_trait]
impl TaskRollback<Forward> for AppModify<Forward> {
    async fn get_rollback_task(&self) -> Result<super::Task<Inverse>> {
        let db = AppDatabase::global().await?;
        let app = db
            .get_app_info(&self.app_id)
            .await?
            .context("App not found")?;

        let backup_app = serde_json::to_string(&app)?;

        Ok(super::Task::App(App::Modify(AppModify {
            task_mode: std::marker::PhantomData,
            app_id: self.app_id.clone(),
            library_path: self.library_path.clone(),
            name: self.name.clone(),
            icon: self.icon.clone(),
            publisher: self.publisher.clone(),
            version: self.version.clone(),
            porter_id: self.porter_id.clone(),
            porter_version: self.porter_version.clone(),
            porter_author: self.porter_author.clone(),
            forward_tasks: self.forward_tasks.clone(),
            inverse_tasks: self.inverse_tasks.clone(),
            backup_app: Some(backup_app),
        })))
    }
}

#[async_trait]
impl TaskPrepare<Forward> for AppModify<Forward> {
    async fn prepare(&self) -> Result<TaskHandle<Forward>> {
        let db = AppDatabase::global().await?;
        let mut app = db
            .get_app_info(&self.app_id)
            .await?
            .context("App not found")?;

        app.name.clone_from(&self.name);
        app.icon.clone_from(&self.icon);
        app.publisher.clone_from(&self.publisher);
        app.version.clone_from(&self.version);
        app.porter_id.clone_from(&self.porter_id);
        app.porter_version.clone_from(&self.porter_version);
        app.porter_author.clone_from(&self.porter_author);
        app.library_path.clone_from(&self.library_path);
        app.forward_tasks.clone_from(&self.forward_tasks);
        app.inverse_tasks.clone_from(&self.inverse_tasks);
        app.timestamp_update = chrono::Utc::now().to_rfc3339();

        let manifest_path = app
            .library_path
            .first()
            .context("Library path is empty")?
            .join(&self.app_id)
            .join("manifest.json");

        let manifest_content = serde_json::to_string_pretty(&app)?;

        Ok(ForwardHandle::AppModify(AppModifyForwardHandle {
            manifest_path,
            manifest_content,
        }))
    }
}

#[derive(Debug)]
pub struct AppModifyForwardHandle {
    manifest_path: PathBuf,
    manifest_content: String,
}

#[async_trait]
impl TaskCommit<Forward> for AppModifyForwardHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        let manifest_path = self.manifest_path.clone();
        let manifest_content = self.manifest_content.clone();

        tokio::task::spawn_blocking(move || {
            std::fs::write(&manifest_path, manifest_content)
                .with_context(|| format!("Failed to write manifest {}", manifest_path.display()))?;
            Ok::<_, anyhow::Error>(())
        })
        .await??;

        let db = AppDatabase::global().await?;
        db.index_app(&self.manifest_path).await?;

        Ok(())
    }
}

#[async_trait]
impl TaskRollback<Inverse> for AppModify<Inverse> {
    async fn get_rollback_task(&self) -> Result<super::Task<Forward>> {
        Ok(super::Task::App(App::Modify(AppModify {
            task_mode: std::marker::PhantomData,
            app_id: self.app_id.clone(),
            library_path: self.library_path.clone(),
            name: self.name.clone(),
            icon: self.icon.clone(),
            publisher: self.publisher.clone(),
            version: self.version.clone(),
            porter_id: self.porter_id.clone(),
            porter_version: self.porter_version.clone(),
            porter_author: self.porter_author.clone(),
            forward_tasks: self.forward_tasks.clone(),
            inverse_tasks: self.inverse_tasks.clone(),
            backup_app: None,
        })))
    }
}

#[async_trait]
impl TaskPrepare<Inverse> for AppModify<Inverse> {
    async fn prepare(&self) -> Result<TaskHandle<Inverse>> {
        let backup_app = if let Some(backup_str) = &self.backup_app {
            Some(serde_json::from_str::<LibraryApp>(backup_str)?)
        } else {
            None
        };

        Ok(InverseHandle::AppModify(AppModifyInverseHandle { backup_app }))
    }
}

#[derive(Debug)]
pub struct AppModifyInverseHandle {
    backup_app: Option<LibraryApp>,
}

#[async_trait]
impl TaskCommit<Inverse> for AppModifyInverseHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        if let Some(app) = self.backup_app {
            let manifest_path = app
                .library_path
                .first()
                .context("Library path is empty")?
                .join(&app.id)
                .join("manifest.json");

            let manifest_content = serde_json::to_string_pretty(&app)?;

            tokio::task::spawn_blocking({
                let manifest_path = manifest_path.clone();
                move || {
                    std::fs::write(&manifest_path, manifest_content).with_context(|| {
                        format!("Failed to write manifest {}", manifest_path.display())
                    })?;
                    Ok::<_, anyhow::Error>(())
                }
            })
            .await??;

            let db = AppDatabase::global().await?;
            db.index_app(&manifest_path).await?;
        }
        Ok(())
    }
}
