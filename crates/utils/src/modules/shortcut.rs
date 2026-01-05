use mslnk::ShellLink;

use crate::prelude::*;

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
) -> Result<ShortcutHandle> {
    let mut shell_link = ShellLink::new(target_path).with_context(|| {
        format!(
            "Failed to create shortcut {}",
            shortcut_dir_path
                .join(format!("{shortcut_name}.lnk"))
                .display()
        )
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

pub fn create_commit(handle: &ShortcutHandle) -> Result<()> {
    handle
        .shell_link
        .create_lnk(&handle.shortcut_path)
        .with_context(|| {
            format!(
                "Failed to create shortcut {}",
                handle.shortcut_path.display()
            )
        })?;
    Ok(())
}

pub fn create(
    shortcut_dir_path: &Path,
    shortcut_name: &str,
    shortcut_icon_path: Option<&str>,
    target_path: &str,
) -> Result<()> {
    let handle = create_prepare(
        shortcut_dir_path,
        shortcut_name,
        shortcut_icon_path,
        target_path,
    )?;
    create_commit(&handle)
}

#[derive(Debug)]
pub struct ShortcutDeleteHandle {
    shortcut_path: PathBuf,
}

#[allow(clippy::needless_pass_by_value)]
pub fn delete_prepare(
    shortcut_dir_path: PathBuf,
    app_name: &str,
) -> Result<Option<ShortcutDeleteHandle>> {
    let shortcut_path = shortcut_dir_path.join(format!("{app_name}.lnk"));
    if shortcut_path.exists() {
        Ok(Some(ShortcutDeleteHandle { shortcut_path }))
    } else {
        Ok(None)
    }
}

pub async fn delete_commit(handle: Option<ShortcutDeleteHandle>) -> Result<()> {
    if let Some(h) = handle {
        tokio::fs::remove_file(&h.shortcut_path)
            .await
            .with_context(|| format!("Failed to delete shortcut {}", h.shortcut_path.display()))?;
    }
    Ok(())
}

pub async fn delete(shortcut_dir_path: PathBuf, app_name: &str) -> Result<()> {
    let handle = delete_prepare(shortcut_dir_path, app_name)?;
    delete_commit(handle).await
}
