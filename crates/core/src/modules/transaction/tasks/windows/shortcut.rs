use async_trait::async_trait;
use utils::windows::{
    shortcut,
    system_info::{get_system_drive_letter, get_username},
};

use crate::{
    prelude::*,
    transaction::tasks::{Handle, Task, TaskDirection, impl_category},
};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Shortcut {
    #[serde(rename = "shortcut.create")]
    Create(ShortcutCreate),
    #[serde(rename = "shortcut.delete")]
    Delete(ShortcutDelete),
}
impl_category!(Shortcut { Create, Delete });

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
pub(crate) struct ShortcutCreate {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    direction: Option<TaskDirection>,
    shortcut_dir_path: ShortcutPath,
    shortcut_name: String,
    shortcut_icon_path: Option<String>,
    target_path: PathBuf,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    existed_before: Option<bool>,
}

#[async_trait]
impl Task for ShortcutCreate {
    fn progress(&self) -> bool {
        false
    }

    async fn get_rollback_task(&self) -> Result<Box<dyn Task>> {
        match self.direction.unwrap_or_default() {
            TaskDirection::Forward => {
                let path = self
                    .shortcut_dir_path
                    .resolve()
                    .context("Failed to resolve shortcut path for inverse operation")?
                    .join(format!("{}.lnk", self.shortcut_name));
                let existed_before = path.exists();

                Ok(Box::new(Shortcut::Create(ShortcutCreate {
                    direction: Some(TaskDirection::Inverse),
                    shortcut_dir_path: self.shortcut_dir_path.clone(),
                    shortcut_name: self.shortcut_name.clone(),
                    shortcut_icon_path: None,
                    target_path: PathBuf::default(),
                    existed_before: Some(existed_before),
                })))
            }
            TaskDirection::Inverse => {
                let existed = self.existed_before.unwrap_or(false);
                if existed {
                    Ok(Box::new(Shortcut::Create(ShortcutCreate {
                        direction: None,
                        shortcut_dir_path: self.shortcut_dir_path.clone(),
                        shortcut_name: self.shortcut_name.clone(),
                        shortcut_icon_path: self.shortcut_icon_path.clone(),
                        target_path: self.target_path.clone(),
                        existed_before: None,
                    })))
                } else {
                    Ok(Box::new(Shortcut::Delete(ShortcutDelete {
                        direction: None,
                        shortcut_path: self.shortcut_dir_path.clone(),
                        shortcut_name: self.shortcut_name.clone(),
                        restore_target_path: None,
                        restore_icon_path: None,
                    })))
                }
            }
        }
    }

    async fn prepare(&self) -> Result<Box<dyn Handle>> {
        match self.direction.unwrap_or_default() {
            TaskDirection::Forward => {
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
                Ok(Box::new(CreateForwardHandle { handle }))
            }
            TaskDirection::Inverse => {
                if self.existed_before.unwrap_or(false) {
                    Ok(Box::new(CreateInverseHandle::None))
                } else {
                    Ok(Box::new(CreateInverseHandle::Delete {
                        path: self
                            .shortcut_dir_path
                            .resolve()
                            .context("Failed to resolve shortcut path")?
                            .join(format!("{}.lnk", self.shortcut_name)),
                    }))
                }
            }
        }
    }
}

#[derive(Debug)]
pub(crate) struct CreateForwardHandle {
    handle: shortcut::ShortcutHandle,
}

#[async_trait]
impl Handle for CreateForwardHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        self.handle.commit().context("Failed to create shortcut")?;
        Ok(())
    }
}

#[derive(Debug)]
pub(crate) enum CreateInverseHandle {
    Delete { path: PathBuf },
    None,
}

#[async_trait]
impl Handle for CreateInverseHandle {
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
pub(crate) struct ShortcutDelete {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    direction: Option<TaskDirection>,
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
impl Task for ShortcutDelete {
    fn progress(&self) -> bool {
        false
    }

    async fn get_rollback_task(&self) -> Result<Box<dyn Task>> {
        match self.direction.unwrap_or_default() {
            TaskDirection::Forward => {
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

                Ok(Box::new(Shortcut::Delete(ShortcutDelete {
                    direction: Some(TaskDirection::Inverse),
                    shortcut_path: self.shortcut_path.clone(),
                    shortcut_name: self.shortcut_name.clone(),
                    restore_target_path,
                    restore_icon_path: None,
                })))
            }
            TaskDirection::Inverse => {
                if self.restore_target_path.is_some() {
                    Ok(Box::new(Shortcut::Create(ShortcutCreate {
                        direction: None,
                        shortcut_dir_path: self.shortcut_path.clone(),
                        shortcut_name: self.shortcut_name.clone(),
                        shortcut_icon_path: self.restore_icon_path.clone(),
                        target_path: self.restore_target_path.clone().unwrap_or_default(),
                        existed_before: None,
                    })))
                } else {
                    Ok(Box::new(Shortcut::Delete(ShortcutDelete {
                        direction: None,
                        shortcut_path: self.shortcut_path.clone(),
                        shortcut_name: self.shortcut_name.clone(),
                        restore_target_path: None,
                        restore_icon_path: None,
                    })))
                }
            }
        }
    }

    async fn prepare(&self) -> Result<Box<dyn Handle>> {
        match self.direction.unwrap_or_default() {
            TaskDirection::Forward => {
                let handle = shortcut::delete(
                    &self
                        .shortcut_path
                        .resolve()
                        .context("Failed to resolve shortcut path")?,
                    &self.shortcut_name,
                )
                .context("Failed to prepare shortcut deletion")?;
                Ok(Box::new(DeleteForwardHandle { handle }))
            }
            TaskDirection::Inverse => Ok(Box::new(DeleteInverseHandle {})),
        }
    }
}

#[derive(Debug)]
pub(crate) struct DeleteForwardHandle {
    handle: Option<shortcut::ShortcutDeleteHandle>,
}

#[async_trait]
impl Handle for DeleteForwardHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        if let Some(h) = self.handle {
            h.commit().await.context("Failed to delete shortcut")?;
        }
        Ok(())
    }
}

#[derive(Debug)]
pub(crate) struct DeleteInverseHandle {}

#[async_trait]
impl Handle for DeleteInverseHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        Ok(())
    }
}
