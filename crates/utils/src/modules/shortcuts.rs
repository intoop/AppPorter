pub mod desktop {
    use mslnk::ShellLink;

    use crate::prelude::*;

    #[derive(Debug, Error)]
    pub enum DesktopShortcutError {
        #[error("Failed to get desktop directory")]
        DesktopDirMissing,
        #[error("Failed to create desktop shortcut {path}")]
        CreateShortcut {
            path: PathBuf,
            #[source]
            source: anyhow::Error,
        },
        #[error("Failed to remove desktop shortcut {path}")]
        RemoveShortcut {
            path: PathBuf,
            #[source]
            source: std::io::Error,
        },
    }

    pub type DesktopShortcutResult<T> = Result<T, DesktopShortcutError>;

    #[must_use]
    pub fn is_exists(app_name: &str) -> bool {
        if let Some(desktop_dir) = dirs::desktop_dir() {
            desktop_dir.join(format!("{app_name}.lnk")).exists()
        } else {
            false
        }
    }
    pub fn create(shell_link: &ShellLink, app_name: &str) -> DesktopShortcutResult<()> {
        let desktop_dir = dirs::desktop_dir().ok_or(DesktopShortcutError::DesktopDirMissing)?;
        let path = desktop_dir.join(format!("{app_name}.lnk"));
        shell_link
            .create_lnk(&path)
            .map_err(|source| DesktopShortcutError::CreateShortcut {
                path: path.clone(),
                source: source.into(),
            })?;
        Ok(())
    }
    pub async fn remove(app_name: &str) -> DesktopShortcutResult<()> {
        if let Some(desktop_dir) = dirs::desktop_dir() {
            let desktop_shortcut = desktop_dir.join(format!("{app_name}.lnk"));
            if desktop_shortcut.exists() {
                tokio::fs::remove_file(&desktop_shortcut)
                    .await
                    .map_err(|source| DesktopShortcutError::RemoveShortcut {
                        path: desktop_shortcut.clone(),
                        source,
                    })?;
            }
        }
        Ok(())
    }
}

pub mod start_menu {
    use app_porter_shared::types::InstallScope;
    use mslnk::ShellLink;

    use crate::{modules::env::Env, prelude::*};

    #[derive(Debug, Error)]
    pub enum StartMenuError {
        #[error("Failed to read environment")]
        Env(#[source] anyhow::Error),
        #[error("Failed to create start menu directory {path}")]
        CreateDir {
            path: String,
            #[source]
            source: std::io::Error,
        },
        #[error("Failed to create start menu shortcut {path}")]
        CreateShortcut {
            path: String,
            #[source]
            source: anyhow::Error,
        },
        #[error("Failed to remove start menu directory {path}")]
        RemoveDir {
            path: String,
            #[source]
            source: std::io::Error,
        },
    }

    pub type StartMenuResult<T> = Result<T, StartMenuError>;

    pub async fn is_exists(
        install_scope: &InstallScope,
        app_id: &str,
        app_name: &str,
    ) -> StartMenuResult<bool> {
        let env = Env::read()
            .await
            .map_err(|e| StartMenuError::Env(e.into()))?;
        let path = match install_scope {
            InstallScope::CurrentUser => format!(
                r"{}:\Users\{}\AppData\Roaming\Microsoft\Windows\Start Menu\Programs\AppPorter-Library\{}\{}.lnk",
                env.system_drive_letter.to_string_lossy(),
                env.username,
                app_id,
                app_name
            ),
            InstallScope::AllUsers => format!(
                r"{}:\ProgramData\Microsoft\Windows\Start Menu\Programs\AppPorter-Library\{}\{}.lnk",
                env.system_drive_letter.to_string_lossy(),
                app_id,
                app_name
            ),
        };
        Ok(Path::new(&path).exists())
    }

    pub async fn create(
        shell_link: &ShellLink,
        install_scope: &InstallScope,
        app_id: &str,
        app_name: &str,
    ) -> StartMenuResult<()> {
        let env = Env::read()
            .await
            .map_err(|e| StartMenuError::Env(e.into()))?;

        let path = match install_scope {
            InstallScope::CurrentUser => format!(
                r"{}:\Users\{}\AppData\Roaming\Microsoft\Windows\Start Menu\Programs\AppPorter-Library\{}",
                env.system_drive_letter.to_string_lossy(),
                env.username,
                app_id
            ),
            InstallScope::AllUsers => format!(
                r"{}:\ProgramData\Microsoft\Windows\Start Menu\Programs\AppPorter-Library\{}",
                env.system_drive_letter.to_string_lossy(),
                app_id
            ),
        };

        tokio::fs::create_dir_all(&path)
            .await
            .map_err(|source| StartMenuError::CreateDir {
                path: path.clone(),
                source,
            })?;

        let shortcut_path = format!(r"{path}\{app_name}.lnk");
        shell_link
            .create_lnk(&shortcut_path)
            .map_err(|source| StartMenuError::CreateShortcut {
                path: shortcut_path.clone(),
                source: source.into(),
            })?;
        Ok(())
    }
    pub async fn remove(install_scope: &InstallScope, app_id: &str) -> StartMenuResult<()> {
        let env = Env::read()
            .await
            .map_err(|e| StartMenuError::Env(e.into()))?;
        let start_menu_path = match install_scope {
            InstallScope::CurrentUser => format!(
                r"{}:\Users\{}\AppData\Roaming\Microsoft\Windows\Start Menu\Programs\AppPorter-Library\{}",
                env.system_drive_letter.to_string_lossy(),
                env.username,
                app_id
            ),
            InstallScope::AllUsers => format!(
                r"{}:\ProgramData\Microsoft\Windows\Start Menu\Programs\AppPorter-Library\{}",
                env.system_drive_letter.to_string_lossy(),
                app_id
            ),
        };
        let start_menu_shortcut = Path::new(&start_menu_path);
        if start_menu_shortcut.exists() {
            tokio::fs::remove_dir_all(start_menu_shortcut)
                .await
                .map_err(|source| StartMenuError::RemoveDir {
                    path: start_menu_path.clone(),
                    source,
                })?;
        }
        Ok(())
    }
}
