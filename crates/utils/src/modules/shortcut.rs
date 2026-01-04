use mslnk::ShellLink;

use crate::prelude::*;

#[derive(Debug, Error)]
pub enum ShortcutError {
    #[error("Failed to create shortcut {shortcut_path}")]
    CreateShortcut {
        shortcut_path: PathBuf,
        #[source]
        source: anyhow::Error,
    },
    #[error("Failed to delete shortcut {shortcut_path}")]
    DeleteShortcut {
        shortcut_path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

pub type ShortcutResult<T> = Result<T, ShortcutError>;

pub struct ShortcutHandle {
    shell_link: ShellLink,
    shortcut_path: PathBuf,
}

impl std::fmt::Debug for ShortcutHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ShortcutHandle")
            .field("shortcut_path", &self.shortcut_path)
            .finish_non_exhaustive()
    }
}

pub fn create_prepare(
    shortcut_dir_path: &Path,
    shortcut_name: &str,
    shortcut_icon_path: Option<&str>,
    target_path: &str,
) -> ShortcutResult<ShortcutHandle> {
    let mut shell_link =
        ShellLink::new(target_path).map_err(|e| ShortcutError::CreateShortcut {
            shortcut_path: shortcut_dir_path.join(format!("{shortcut_name}.lnk")),
            source: e.into(),
        })?;

    if let Some(shortcut_icon_path) = shortcut_icon_path {
        shell_link.set_icon_location(Some(shortcut_icon_path.to_owned()));
    }

    let shortcut_path = shortcut_dir_path.join(format!("{shortcut_name}.lnk"));
    Ok(ShortcutHandle {
        shell_link,
        shortcut_path,
    })
}

pub fn create_commit(handle: ShortcutHandle) -> ShortcutResult<()> {
    handle
        .shell_link
        .create_lnk(&handle.shortcut_path)
        .map_err(|source| ShortcutError::CreateShortcut {
            shortcut_path: handle.shortcut_path,
            source: source.into(),
        })?;
    Ok(())
}

pub fn create(
    shortcut_dir_path: &Path,
    shortcut_name: &str,
    shortcut_icon_path: Option<&str>,
    target_path: &str,
) -> ShortcutResult<()> {
    let handle = create_prepare(shortcut_dir_path, shortcut_name, shortcut_icon_path, target_path)?;
    create_commit(handle)
}

#[derive(Debug)]
pub struct ShortcutDeleteHandle {
    shortcut_path: PathBuf,
}

#[allow(clippy::needless_pass_by_value)]
pub fn delete_prepare(shortcut_dir_path: PathBuf, app_name: &str) -> ShortcutResult<Option<ShortcutDeleteHandle>> {
    let shortcut_path = shortcut_dir_path.join(format!("{app_name}.lnk"));
    if shortcut_path.exists() {
        Ok(Some(ShortcutDeleteHandle { shortcut_path }))
    } else {
        Ok(None)
    }
}

pub async fn delete_commit(handle: Option<ShortcutDeleteHandle>) -> ShortcutResult<()> {
    if let Some(h) = handle {
        tokio::fs::remove_file(&h.shortcut_path)
            .await
            .map_err(|source| ShortcutError::DeleteShortcut {
                shortcut_path: h.shortcut_path,
                source,
            })?;
    }
    Ok(())
}

pub async fn delete(shortcut_dir_path: PathBuf, app_name: &str) -> ShortcutResult<()> {
    let handle = delete_prepare(shortcut_dir_path, app_name)?;
    delete_commit(handle).await
}
