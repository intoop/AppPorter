use windows_registry::CURRENT_USER;

use crate::prelude::*;

#[derive(Debug, Error)]
pub enum ContextMenuError {
    #[error("Failed to get current exe path")]
    CurrentExe(#[source] std::io::Error),
    #[error("Failed to convert exe path to string")]
    ExePathToString,
    #[error("Failed to create registry key {key}: {message}")]
    CreateKey { key: String, message: String },
    #[error("Failed to set registry value {value} in key {key}: {message}")]
    SetValue {
        key: String,
        value: String,
        message: String,
    },
    #[error("Failed to remove registry tree {key}: {message}")]
    RemoveTree { key: String, message: String },
    #[error("Failed to open registry key {key}: {message}")]
    OpenKey { key: String, message: String },
}

pub type ContextMenuResult<T> = Result<T, ContextMenuError>;

const SUPPORTED_EXTENSIONS: [&str; 8] = ["zip", "7z", "rar", "tar", "gz", "bz2", "xz", "cab"];

pub fn register() -> ContextMenuResult<()> {
    let app_path = std::env::current_exe()
        .map_err(ContextMenuError::CurrentExe)?
        .to_str()
        .ok_or(ContextMenuError::ExePathToString)?
        .to_owned();

    for ext in SUPPORTED_EXTENSIONS {
        let base_path =
            format!("Software\\Classes\\SystemFileAssociations\\.{ext}\\shell\\AppPorter");

        let shell_key =
            CURRENT_USER
                .create(&base_path)
                .map_err(|e| ContextMenuError::CreateKey {
                    key: base_path.clone(),
                    message: e.to_string(),
                })?;
        shell_key
            .set_string("", "Install using AppPorter")
            .map_err(|e| ContextMenuError::SetValue {
                key: base_path.clone(),
                value: String::new(),
                message: e.to_string(),
            })?;
        shell_key
            .set_string("Icon", &app_path)
            .map_err(|e| ContextMenuError::SetValue {
                key: base_path.clone(),
                value: "Icon".to_string(),
                message: e.to_string(),
            })?;

        let command_path = format!("{base_path}\\command");
        CURRENT_USER
            .create(&command_path)
            .map_err(|e| ContextMenuError::CreateKey {
                key: command_path.clone(),
                message: e.to_string(),
            })?
            .set_string("", format!(r#""{app_path}" preview "%1""#))
            .map_err(|e| ContextMenuError::SetValue {
                key: command_path.clone(),
                value: String::new(),
                message: e.to_string(),
            })?;
    }

    Ok(())
}

pub fn unregister() -> ContextMenuResult<()> {
    for ext in SUPPORTED_EXTENSIONS {
        let base_path =
            format!("Software\\Classes\\SystemFileAssociations\\.{ext}\\shell\\AppPorter");
        CURRENT_USER
            .remove_tree(&base_path)
            .map_err(|e| ContextMenuError::RemoveTree {
                key: base_path,
                message: e.to_string(),
            })?;
    }
    Ok(())
}

pub fn check_and_fix() -> ContextMenuResult<bool> {
    let app_path = std::env::current_exe()
        .map_err(ContextMenuError::CurrentExe)?
        .to_str()
        .ok_or(ContextMenuError::ExePathToString)?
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
