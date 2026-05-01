use windows_registry::CURRENT_USER;

use crate::prelude::*;

const SUPPORTED_EXTENSIONS: [&str; 8] = ["zip", "7z", "rar", "tar", "gz", "bz2", "xz", "cab"];

pub fn register() -> Result<()> {
    let app_path = std::env::current_exe()
        .context("Failed to get current exe path")?
        .to_str()
        .context("Failed to convert exe path to string")?
        .to_owned();

    for ext in SUPPORTED_EXTENSIONS {
        let base_path =
            format!("Software\\Classes\\SystemFileAssociations\\.{ext}\\shell\\AppPorter");

        let shell_key = CURRENT_USER
            .create(&base_path)
            .with_context(|| format!("Failed to create registry key {base_path}"))?;
        shell_key
            .set_string("", "Install using AppPorter")
            .with_context(|| format!("Failed to set display name in {base_path}"))?;
        shell_key
            .set_string("Icon", &app_path)
            .with_context(|| format!("Failed to set icon in {base_path}"))?;

        let command_path = format!("{base_path}\\command");
        CURRENT_USER
            .create(&command_path)
            .with_context(|| format!("Failed to create registry key {command_path}"))?
            .set_string("", format!(r#""{app_path}" preview "%1""#))
            .with_context(|| format!("Failed to set command in {command_path}"))?;
    }

    Ok(())
}

pub fn unregister() -> Result<()> {
    for ext in SUPPORTED_EXTENSIONS {
        let base_path =
            format!("Software\\Classes\\SystemFileAssociations\\.{ext}\\shell\\AppPorter");
        CURRENT_USER
            .remove_tree(&base_path)
            .with_context(|| format!("Failed to remove registry tree {base_path}"))?;
    }
    Ok(())
}

pub fn check_and_fix() -> Result<bool> {
    let app_path = std::env::current_exe()
        .context("Failed to get current exe path")?
        .to_str()
        .context("Failed to convert exe path to string")?
        .to_owned();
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
