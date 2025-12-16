pub mod desktop {
    use mslnk::ShellLink;

    use crate::prelude::*;

    #[must_use]
    pub fn is_exists(app_name: &str) -> bool {
        if let Some(desktop_dir) = dirs::desktop_dir() {
            desktop_dir.join(format!("{app_name}.lnk")).exists()
        } else {
            false
        }
    }
    pub fn create(shell_link: &ShellLink, app_name: &str) -> Result<()> {
        shell_link.create_lnk(format!(
            r"{}\{}.lnk",
            dirs::desktop_dir()
                .ok_or(err!("Failed to get desktop directory"))?
                .to_string_lossy(),
            app_name
        ))?;
        Ok(())
    }
    pub async fn remove(app_name: &str) -> Result<()> {
        if let Some(desktop_dir) = dirs::desktop_dir() {
            let desktop_shortcut = desktop_dir.join(format!("{app_name}.lnk"));
            if desktop_shortcut.exists() {
                tokio::fs::remove_file(desktop_shortcut).await?;
            }
        }
        Ok(())
    }
}

pub mod start_menu {
    use app_porter_shared::types::InstallScope;
    use mslnk::ShellLink;

    use crate::{modules::env::Env, prelude::*};

    pub async fn is_exists(
        install_scope: &InstallScope,
        app_id: &str,
        app_name: &str,
    ) -> Result<bool> {
        let env = Env::read().await?;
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
    ) -> Result<()> {
        let env = Env::read().await?;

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

        tokio::fs::create_dir_all(&path).await?;

        shell_link.create_lnk(format!(r"{path}\{app_name}.lnk"))?;
        Ok(())
    }

    pub async fn remove(install_scope: &InstallScope, app_id: &str) -> Result<()> {
        let env = Env::read().await?;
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
            tokio::fs::remove_dir_all(start_menu_shortcut).await?;
        }
        Ok(())
    }
}
