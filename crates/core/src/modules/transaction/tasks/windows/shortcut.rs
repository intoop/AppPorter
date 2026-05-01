use async_trait::async_trait;
use utils::{
    shortcut,
    system_info::{get_system_drive_letter, get_username},
};

use super::{Forward, HandleForwardEnum, HandleInverseEnum, Inverse, Task, TaskCommit};
use crate::{
    prelude::*,
    transaction::tasks::{Category, CategoryEnum, Handle, Mode},
};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Shortcut<M: Mode> {
    #[serde(rename = "shortcut.create")]
    Create(ShortcutCreate<M>),
    #[serde(rename = "shortcut.delete")]
    Delete(ShortcutDelete<M>),
}

impl Category<Forward> for Shortcut<Forward> {
    fn resolve(self) -> Box<dyn Task<Forward>> {
        match self {
            Shortcut::Create(task) => Box::new(task),
            Shortcut::Delete(task) => Box::new(task),
        }
    }
}

impl Category<Inverse> for Shortcut<Inverse> {
    fn resolve(self) -> Box<dyn Task<Inverse>> {
        match self {
            Shortcut::Create(task) => Box::new(task),
            Shortcut::Delete(task) => Box::new(task),
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ShortcutPath {
    Desktop,
    StartMenu { scope: Scope, id: String },
    Library,
    StartUp,
    Custom(PathBuf),
}

impl ShortcutPath {
    fn resolve(&self) -> Option<PathBuf> {
        match self {
            ShortcutPath::Desktop => dirs::desktop_dir(),
            ShortcutPath::StartMenu { scope, id } => Some({
                let system_drive_letter = get_system_drive_letter();
                let username = get_username().ok()?;
                match scope {
                    Scope::CurrentUser => PathBuf::from(format!(
                        r"{system_drive_letter}:\Users\{username}\AppData\Roaming\Microsoft\Windows\Start Menu\Programs\AppPorter-Library\{id}",
                    )),
                    Scope::AllUsers => PathBuf::from(format!(
                        r"{system_drive_letter}:\ProgramData\Microsoft\Windows\Start Menu\Programs\AppPorter-Library\{id}",
                    )),
                }
            }),
            ShortcutPath::Library => todo!(),
            ShortcutPath::StartUp => todo!(),
            ShortcutPath::Custom(path) => Some(path.clone()),
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub(crate) struct ShortcutCreate<M: Mode> {
    #[serde(skip)]
    task_mode: std::marker::PhantomData<M>,
    shortcut_dir_path: ShortcutPath,
    shortcut_name: String,
    shortcut_icon_path: Option<String>,
    target_path: PathBuf,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    existed_before: Option<bool>,
}

#[async_trait]
impl Task<Forward> for ShortcutCreate<Forward> {
    fn progress(&self) -> bool {
        false
    }

    async fn get_rollback_task(&self) -> Result<CategoryEnum<Inverse>> {
        let path = self
            .shortcut_dir_path
            .resolve()
            .context("Failed to resolve shortcut path for inverse operation")?
            .join(format!("{}.lnk", self.shortcut_name));
        let existed_before = path.exists();

        Ok(CategoryEnum::Shortcut(Shortcut::Create(ShortcutCreate {
            task_mode: std::marker::PhantomData,
            shortcut_dir_path: self.shortcut_dir_path.clone(),
            shortcut_name: self.shortcut_name.clone(),
            shortcut_icon_path: None,
            target_path: PathBuf::default(),
            existed_before: Some(existed_before),
        })))
    }

    async fn prepare(&self) -> Result<Handle<Forward>> {
        let resolved_dir = self
            .shortcut_dir_path
            .resolve()
            .context("Failed to resolve shortcut path")?;

        let handle = shortcut::create(
            &resolved_dir,
            &self.shortcut_name,
            self.shortcut_icon_path.as_deref(),
            &self.target_path,
        )
        .with_context(|| {
            format!(
                "Failed to prepare shortcut creation for {} in {}",
                self.shortcut_name,
                resolved_dir.display()
            )
        })?;
        Ok(HandleForwardEnum::ShortcutCreate(Box::new(
            CreateForwardHandle { handle },
        )))
    }
}

#[derive(Debug)]
pub(crate) struct CreateForwardHandle {
    handle: shortcut::ShortcutHandle,
}

#[async_trait]
impl TaskCommit<Forward> for CreateForwardHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        self.handle.commit().context("Failed to create shortcut")?;
        Ok(())
    }
}

#[async_trait]
impl Task<Inverse> for ShortcutCreate<Inverse> {
    fn progress(&self) -> bool {
        false
    }

    async fn get_rollback_task(&self) -> Result<CategoryEnum<Forward>> {
        let existed = self.existed_before.unwrap_or(false);
        if existed {
            Ok(CategoryEnum::Shortcut(Shortcut::Create(ShortcutCreate {
                task_mode: std::marker::PhantomData,
                shortcut_dir_path: self.shortcut_dir_path.clone(),
                shortcut_name: self.shortcut_name.clone(),
                shortcut_icon_path: self.shortcut_icon_path.clone(),
                target_path: self.target_path.clone(),
                existed_before: None,
            })))
        } else {
            Ok(CategoryEnum::Shortcut(Shortcut::Delete(ShortcutDelete {
                task_mode: std::marker::PhantomData,
                shortcut_path: self.shortcut_dir_path.clone(),
                shortcut_name: self.shortcut_name.clone(),
                restore_target_path: None,
                restore_icon_path: None,
            })))
        }
    }

    async fn prepare(&self) -> Result<Handle<Inverse>> {
        if self.existed_before.unwrap_or(false) {
            Ok(HandleInverseEnum::ShortcutCreate(CreateInverseHandle::None))
        } else {
            Ok(HandleInverseEnum::ShortcutCreate(
                CreateInverseHandle::Delete {
                    path: self
                        .shortcut_dir_path
                        .resolve()
                        .context("Failed to resolve shortcut path")?
                        .join(format!("{}.lnk", self.shortcut_name)),
                },
            ))
        }
    }
}

#[derive(Debug)]
pub(crate) enum CreateInverseHandle {
    Delete { path: PathBuf },
    None,
}

#[async_trait]
impl TaskCommit<Inverse> for CreateInverseHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        match *self {
            CreateInverseHandle::Delete { path } => {
                if path.exists() {
                    tokio::fs::remove_file(&path).await.with_context(|| {
                        format!("Failed to delete shortcut at {}", path.display())
                    })?;
                }
            }
            CreateInverseHandle::None => {}
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub(crate) struct ShortcutDelete<M: Mode> {
    #[serde(skip)]
    task_mode: std::marker::PhantomData<M>,
    shortcut_path: ShortcutPath,
    shortcut_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    restore_target_path: Option<PathBuf>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    restore_icon_path: Option<String>,
}

#[async_trait]
impl Task<Forward> for ShortcutDelete<Forward> {
    fn progress(&self) -> bool {
        false
    }

    async fn get_rollback_task(&self) -> Result<CategoryEnum<Inverse>> {
        let path = self
            .shortcut_path
            .resolve()
            .context("Failed to resolve shortcut path")?
            .join(format!("{}.lnk", self.shortcut_name));

        let restore_target_path = if path.exists() {
            Some(PathBuf::new())
        } else {
            None
        };

        Ok(CategoryEnum::Shortcut(Shortcut::Delete(ShortcutDelete {
            task_mode: std::marker::PhantomData,
            shortcut_path: self.shortcut_path.clone(),
            shortcut_name: self.shortcut_name.clone(),
            restore_target_path,
            restore_icon_path: None,
        })))
    }

    async fn prepare(&self) -> Result<Handle<Forward>> {
        let handle = shortcut::delete(
            &self
                .shortcut_path
                .resolve()
                .context("Failed to resolve shortcut path")?,
            &self.shortcut_name,
        )
        .context("Failed to prepare shortcut deletion")?;
        Ok(HandleForwardEnum::ShortcutDelete(DeleteForwardHandle {
            handle,
        }))
    }
}

#[derive(Debug)]
pub(crate) struct DeleteForwardHandle {
    handle: Option<shortcut::ShortcutDeleteHandle>,
}

#[async_trait]
impl TaskCommit<Forward> for DeleteForwardHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        if let Some(h) = self.handle {
            h.commit().await.context("Failed to delete shortcut")?;
        }
        Ok(())
    }
}

#[async_trait]
impl Task<Inverse> for ShortcutDelete<Inverse> {
    fn progress(&self) -> bool {
        false
    }

    async fn get_rollback_task(&self) -> Result<CategoryEnum<Forward>> {
        if self.restore_target_path.is_some() {
            Ok(CategoryEnum::Shortcut(Shortcut::Create(ShortcutCreate {
                task_mode: std::marker::PhantomData,
                shortcut_dir_path: self.shortcut_path.clone(),
                shortcut_name: self.shortcut_name.clone(),
                shortcut_icon_path: self.restore_icon_path.clone(),
                target_path: self.restore_target_path.clone().unwrap_or_default(),
                existed_before: None,
            })))
        } else {
            Ok(CategoryEnum::Shortcut(Shortcut::Delete(ShortcutDelete {
                task_mode: std::marker::PhantomData,
                shortcut_path: self.shortcut_path.clone(),
                shortcut_name: self.shortcut_name.clone(),
                restore_target_path: None,
                restore_icon_path: None,
            })))
        }
    }

    async fn prepare(&self) -> Result<Handle<Inverse>> {
        Ok(HandleInverseEnum::ShortcutDelete(DeleteInverseHandle {}))
    }
}

#[derive(Debug)]
pub(crate) struct DeleteInverseHandle {}

#[async_trait]
impl TaskCommit<Inverse> for DeleteInverseHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        Ok(())
    }
}
