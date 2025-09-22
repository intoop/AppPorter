use crate::core::library::InstallScope;
use crate::core::utils::Env;
use crate::prelude::*;
use mslnk::ShellLink;

pub(crate) fn create_desktop_shortcut(shell_link: &ShellLink, app_name: &str) -> Result<()> {
    shell_link.create_lnk(format!(
        r"{}\{}.lnk",
        dirs::desktop_dir()
            .ok_or(err!("Failed to get desktop directory"))?
            .to_string_lossy(),
        app_name
    ))?;
    Ok(())
}

pub(crate) async fn create_start_menu_shortcut(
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

    fs::create_dir_all(&path).await?;

    shell_link.create_lnk(format!(r"{}\{}.lnk", path, app_name))?;
    Ok(())
}

pub(crate) async fn remove_desktop_shortcut(app_name: &str) -> Result<()> {
    if let Some(desktop_dir) = dirs::desktop_dir() {
        let desktop_shortcut = desktop_dir.join(format!("{app_name}.lnk"));
        if desktop_shortcut.exists() {
            fs::remove_file(desktop_shortcut).await?;
        }
    }
    Ok(())
}

pub(crate) async fn remove_start_menu_shortcut(
    install_scope: &InstallScope,
    app_id: &str,
) -> Result<()> {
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
        fs::remove_dir_all(start_menu_shortcut).await?;
    }
    Ok(())
}
