use crate::prelude::*;
use windows_registry::CURRENT_USER;

const SUPPORTED_EXTENSIONS: [&str; 8] = ["zip", "7z", "rar", "tar", "gz", "bz2", "xz", "cab"];

fn get_app_path() -> Result<String> {
    let app_path = std::env::current_exe().code(Error::Unknown)?;
    Ok(app_path.to_str().code(Error::InvalidUtf8Path)?.to_owned())
}

#[tracing::instrument]
pub fn register() -> Result<()> {
    let app_path = get_app_path()?;

    for ext in SUPPORTED_EXTENSIONS {
        let base_path =
            format!("Software\\Classes\\SystemFileAssociations\\.{ext}\\shell\\AppPorter");

        let shell_key = CURRENT_USER.create(&base_path).code(Error::Unknown)?;
        shell_key
            .set_string("", "Install using AppPorter")
            .code(Error::Unknown)?;
        shell_key
            .set_string("Icon", &app_path)
            .code(Error::Unknown)?;

        let command_path = format!("{base_path}\\command");
        CURRENT_USER
            .create(&command_path)
            .code(Error::Unknown)?
            .set_string("", format!(r#""{app_path}" preview "%1""#))
            .code(Error::Unknown)?;
    }

    Ok(())
}

#[tracing::instrument]
pub fn unregister() -> Result<()> {
    for ext in SUPPORTED_EXTENSIONS {
        let base_path =
            format!("Software\\Classes\\SystemFileAssociations\\.{ext}\\shell\\AppPorter");
        CURRENT_USER.remove_tree(&base_path).code(Error::Unknown)?;
    }
    Ok(())
}

#[tracing::instrument]
pub fn check_and_fix() -> Result<bool> {
    let app_path = get_app_path()?;
    let expected_command = format!(r#""{app_path}" preview "%1""#);
    let expected_display_name = "Install using AppPorter";

    let mut any_exists = false;
    let mut needs_fix = false;

    for ext in SUPPORTED_EXTENSIONS {
        let base_path =
            format!("Software\\Classes\\SystemFileAssociations\\.{ext}\\shell\\AppPorter");

        if let Ok(shell_key) = CURRENT_USER.open(&base_path) {
            any_exists = true;

            let current_display_name = shell_key.get_string("").unwrap_or_default();
            if current_display_name != expected_display_name {
                needs_fix = true;
                break;
            }

            let current_icon = shell_key.get_string("Icon").unwrap_or_default();
            if current_icon != app_path {
                needs_fix = true;
                break;
            }

            let command_path = format!("{base_path}\\command");
            if let Ok(command_key) = CURRENT_USER.open(&command_path) {
                let current_command = command_key.get_string("").unwrap_or_default();
                if current_command != expected_command {
                    needs_fix = true;
                    break;
                }
            } else {
                needs_fix = true;
                break;
            }
        }
    }

    if needs_fix {
        register()?;
    }

    Ok(any_exists)
}
