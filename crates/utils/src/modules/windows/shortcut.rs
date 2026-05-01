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

pub fn create(
    shortcut_dir_path: &Path,
    shortcut_name: &str,
    shortcut_icon_path: Option<&str>,
    target_path: &Path,
) -> Result<ShortcutHandle> {
    let mut shell_link = ShellLink::default();

    let parent = target_path
        .parent()
        .ok_or_else(|| anyhow!("Target path has no parent directory"))?;
    let parent_str = parent
        .to_str()
        .ok_or_else(|| anyhow!("Parent path contains invalid UTF-8"))?;
    shell_link.set_working_dir(Some(parent_str.to_owned()));
    let file_name = target_path
        .file_name()
        .ok_or_else(|| anyhow!("Target path has no file name"))?;
    let file_name_str = file_name
        .to_str()
        .ok_or_else(|| anyhow!("File name contains invalid UTF-8"))?;
    shell_link.set_relative_path(Some(format!("./{file_name_str}")));

    if let Some(shortcut_icon_path) = shortcut_icon_path {
        shell_link.set_icon_location(Some(shortcut_icon_path.to_owned()));
    }

    std::fs::create_dir_all(shortcut_dir_path).with_context(|| {
        format!(
            "Failed to create shortcut directory {}",
            shortcut_dir_path.display()
        )
    })?;

    let shortcut_path = shortcut_dir_path.join(format!("{shortcut_name}.lnk"));
    Ok(ShortcutHandle {
        shell_link,
        shortcut_path,
    })
}

impl ShortcutHandle {
    pub fn commit(self) -> Result<()> {
        self.shell_link
            .create_lnk(self.shortcut_path.display().to_string())
            .with_context(|| {
                format!("Failed to create shortcut {}", self.shortcut_path.display())
            })?;
        Ok(())
    }
}

#[derive(Debug)]
pub struct ShortcutDeleteHandle {
    shortcut_path: PathBuf,
}

pub fn delete(shortcut_dir_path: &Path, app_name: &str) -> Result<Option<ShortcutDeleteHandle>> {
    let shortcut_path = shortcut_dir_path.join(format!("{app_name}.lnk"));
    if shortcut_path.exists() {
        Ok(Some(ShortcutDeleteHandle { shortcut_path }))
    } else {
        Ok(None)
    }
}

impl ShortcutDeleteHandle {
    pub async fn commit(self) -> Result<()> {
        tokio::fs::remove_file(&self.shortcut_path)
            .await
            .with_context(|| {
                format!("Failed to delete shortcut {}", self.shortcut_path.display())
            })?;
        Ok(())
    }
}
