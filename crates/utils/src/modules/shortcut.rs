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

pub fn create(
    shortcut_dir_path: &Path,
    shortcut_name: &str,
    shortcut_icon_path: Option<&str>,
    target_path: &str,
) -> ShortcutResult<()> {
    let mut shell_link =
        ShellLink::new(target_path).map_err(|e| ShortcutError::CreateShortcut {
            shortcut_path: shortcut_dir_path.join(format!("{shortcut_name}.lnk")),
            source: e.into(),
        })?;

    if let Some(shortcut_icon_path) = shortcut_icon_path {
        shell_link.set_icon_location(Some(shortcut_icon_path.to_owned()));
    }

    let shortcut_path = shortcut_dir_path.join(format!("{shortcut_name}.lnk"));
    shell_link
        .create_lnk(&shortcut_path)
        .map_err(|source| ShortcutError::CreateShortcut {
            shortcut_path,
            source: source.into(),
        })?;
    Ok(())
}
pub async fn delete(shortcut_dir_path: PathBuf, app_name: &str) -> ShortcutResult<()> {
    let shortcut_path = shortcut_dir_path.join(format!("{app_name}.lnk"));
    if shortcut_path.exists() {
        tokio::fs::remove_file(&shortcut_path)
            .await
            .map_err(|source| ShortcutError::DeleteShortcut {
                shortcut_path,
                source,
            })?;
    }

    Ok(())
}
