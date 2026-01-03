use std::{env, path::Path};

use appporter_shared::types::Scope;
use windows_registry::{CURRENT_USER, LOCAL_MACHINE};

use crate::{library::App, prelude::*};

#[derive(Debug, Error)]
pub(crate) enum RegistryError {
    #[error("Failed to open registry key {key} for {scope}")]
    OpenKey {
        key: String,
        scope: String,
        #[source]
        source: anyhow::Error,
    },
    #[error("Failed to create registry key {key} for {scope}")]
    CreateKey {
        key: String,
        scope: String,
        #[source]
        source: anyhow::Error,
    },
    #[error("Failed to set registry value {value} in key {key}")]
    SetValue {
        key: String,
        value: String,
        #[source]
        source: anyhow::Error,
    },
    #[error("Missing exe_path in app configuration")]
    MissingExePath,
    #[error("Failed to get current executable path")]
    CurrentExe(#[source] std::io::Error),
    #[error("Failed to remove registry tree {key}")]
    RemoveTree {
        key: String,
        #[source]
        source: anyhow::Error,
    },
}

pub(crate) type RegistryResult<T> = Result<T, RegistryError>;

#[must_use]
pub(crate) fn is_exists(app_id: &str, scope: Scope) -> bool {
    match scope {
        Scope::CurrentUser => {
            let key =
                format!(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\AppPorter {app_id}");
            CURRENT_USER.open(&key).is_ok()
        }
        Scope::AllUsers => {
            let key =
                format!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\AppPorter {app_id}");
            LOCAL_MACHINE.open(&key).is_ok()
        }
    }
}

pub(crate) fn create(config: &App, contents_path: &Path) -> RegistryResult<()> {
    let key_path = match config.scope {
        Scope::CurrentUser => format!(
            r"Software\Microsoft\Windows\CurrentVersion\Uninstall\AppPorter {}",
            config.id
        ),
        Scope::AllUsers => format!(
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\AppPorter {}",
            config.id
        ),
    };

    let scope = match config.scope {
        Scope::CurrentUser => "current_user",
        Scope::AllUsers => "all_users",
    };

    let key = match config.scope {
        Scope::CurrentUser => {
            CURRENT_USER
                .create(&key_path)
                .map_err(|e| RegistryError::CreateKey {
                    key: key_path.clone(),
                    scope: scope.to_string(),
                    source: e.into(),
                })?
        }
        Scope::AllUsers => {
            LOCAL_MACHINE
                .create(&key_path)
                .map_err(|e| RegistryError::CreateKey {
                    key: key_path.clone(),
                    scope: scope.to_string(),
                    source: e.into(),
                })?
        }
    };

    key.set_string("Comments", "Installed with AppPorter")
        .map_err(|e| RegistryError::SetValue {
            key: key_path.clone(),
            value: "Comments".to_string(),
            source: e.into(),
        })?;
    key.set_string(
        "DisplayIcon",
        contents_path
            .join(
                &config
                    .exe_path
                    .clone()
                    .ok_or(RegistryError::MissingExePath)?,
            )
            .to_string_lossy(),
    )
    .map_err(|e| RegistryError::SetValue {
        key: key_path.clone(),
        value: "DisplayIcon".to_string(),
        source: e.into(),
    })?;
    key.set_string("DisplayName", &config.info.name)
        .map_err(|e| RegistryError::SetValue {
            key: key_path.clone(),
            value: "DisplayName".to_string(),
            source: e.into(),
        })?;
    if let Some(version) = &config.info.version {
        key.set_string("DisplayVersion", version)
            .map_err(|e| RegistryError::SetValue {
                key: key_path.clone(),
                value: "DisplayVersion".to_string(),
                source: e.into(),
            })?;
    }
    key.set_string("InstallLocation", contents_path.to_string_lossy())
        .map_err(|e| RegistryError::SetValue {
            key: key_path.clone(),
            value: "InstallLocation".to_string(),
            source: e.into(),
        })?;
    key.set_u32("NoModify", 0)
        .map_err(|e| RegistryError::SetValue {
            key: key_path.clone(),
            value: "NoModify".to_string(),
            source: e.into(),
        })?;
    key.set_u32("NoRemove", 0)
        .map_err(|e| RegistryError::SetValue {
            key: key_path.clone(),
            value: "NoRemove".to_string(),
            source: e.into(),
        })?;
    key.set_u32("NoRepair", 0)
        .map_err(|e| RegistryError::SetValue {
            key: key_path.clone(),
            value: "NoRepair".to_string(),
            source: e.into(),
        })?;
    if let Some(publisher) = &config.info.publisher {
        key.set_string("Publisher", publisher)
            .map_err(|e| RegistryError::SetValue {
                key: key_path.clone(),
                value: "Publisher".to_string(),
                source: e.into(),
            })?;
    }
    key.set_string(
        "UninstallString",
        format!(
            "\"{}\" uninstall {}",
            env::current_exe()
                .map_err(RegistryError::CurrentExe)?
                .to_string_lossy(),
            config.id
        ),
    )
    .map_err(|e| RegistryError::SetValue {
        key: key_path.clone(),
        value: "UninstallString".to_string(),
        source: e.into(),
    })?;
    Ok(())
}

pub(crate) fn remove(app_id: &str, scope: Scope) -> RegistryResult<()> {
    let key;

    match scope {
        Scope::CurrentUser => {
            key =
                format!(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\AppPorter {app_id}");
            if CURRENT_USER.open(&key).is_ok() {
                CURRENT_USER
                    .remove_tree(&key)
                    .map_err(|e| RegistryError::RemoveTree {
                        key: key.clone(),
                        source: e.into(),
                    })?;
            }
        }
        Scope::AllUsers => {
            key =
                format!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\AppPorter {app_id}");
            if LOCAL_MACHINE.open(&key).is_ok() {
                LOCAL_MACHINE
                    .remove_tree(&key)
                    .map_err(|e| RegistryError::RemoveTree {
                        key: key.clone(),
                        source: e.into(),
                    })?;
            }
        }
    }
    Ok(())
}
