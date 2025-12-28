use std::{env, path::Path};

use app_porter_shared::types::InstallScope;
use windows_registry::{CURRENT_USER, LOCAL_MACHINE};

use crate::{library::App, prelude::*};

#[derive(Debug, Error)]
pub(crate) enum RegistryError {
    #[error("Failed to open registry key {key} for {scope}")]
    OpenKey {
        key: String,
        scope: &'static str,
        #[source]
        source: anyhow::Error,
    },
    #[error("Failed to create registry key {key} for {scope}")]
    CreateKey {
        key: String,
        scope: &'static str,
        #[source]
        source: anyhow::Error,
    },
    #[error("Failed to set registry value {value} in key {key}")]
    SetValue {
        key: String,
        value: &'static str,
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
pub(crate) fn is_exists(app_id: &str, install_scope: InstallScope) -> bool {
    match install_scope {
        InstallScope::CurrentUser => {
            let key =
                format!(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\AppPorter {app_id}");
            CURRENT_USER.open(&key).is_ok()
        }
        InstallScope::AllUsers => {
            let key =
                format!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\AppPorter {app_id}");
            LOCAL_MACHINE.open(&key).is_ok()
        }
    }
}

pub(crate) fn backup(
    app_id: &str,
    install_scope: InstallScope,
) -> RegistryResult<serde_json::Value> {
    use serde_json::json;

    let key_path = match install_scope {
        InstallScope::CurrentUser => {
            format!(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\AppPorter {app_id}")
        }
        InstallScope::AllUsers => {
            format!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\AppPorter {app_id}")
        }
    };

    let key = match install_scope {
        InstallScope::CurrentUser => {
            CURRENT_USER
                .open(&key_path)
                .map_err(|e| RegistryError::OpenKey {
                    key: key_path.clone(),
                    scope: "current_user",
                    source: e.into(),
                })?
        }
        InstallScope::AllUsers => {
            LOCAL_MACHINE
                .open(&key_path)
                .map_err(|e| RegistryError::OpenKey {
                    key: key_path.clone(),
                    scope: "all_users",
                    source: e.into(),
                })?
        }
    };

    let mut values = serde_json::Map::new();

    if let Ok(v) = key.get_string("DisplayName") {
        values.insert("DisplayName".to_string(), json!(v));
    }
    if let Ok(v) = key.get_string("DisplayVersion") {
        values.insert("DisplayVersion".to_string(), json!(v));
    }
    if let Ok(v) = key.get_string("pub(crate)lisher") {
        values.insert("pub(crate)lisher".to_string(), json!(v));
    }
    if let Ok(v) = key.get_string("InstallLocation") {
        values.insert("InstallLocation".to_string(), json!(v));
    }
    if let Ok(v) = key.get_string("DisplayIcon") {
        values.insert("DisplayIcon".to_string(), json!(v));
    }
    if let Ok(v) = key.get_string("UninstallString") {
        values.insert("UninstallString".to_string(), json!(v));
    }
    if let Ok(v) = key.get_string("Comments") {
        values.insert("Comments".to_string(), json!(v));
    }

    Ok(json!(values))
}

pub(crate) fn create(config: &App, contents_path: &Path) -> RegistryResult<()> {
    let key_path = match config.install_scope {
        InstallScope::CurrentUser => format!(
            r"Software\Microsoft\Windows\CurrentVersion\Uninstall\AppPorter {}",
            config.id
        ),
        InstallScope::AllUsers => format!(
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\AppPorter {}",
            config.id
        ),
    };

    let scope = match config.install_scope {
        InstallScope::CurrentUser => "current_user",
        InstallScope::AllUsers => "all_users",
    };

    let key = match config.install_scope {
        InstallScope::CurrentUser => {
            CURRENT_USER
                .create(&key_path)
                .map_err(|e| RegistryError::CreateKey {
                    key: key_path.clone(),
                    scope,
                    source: e.into(),
                })?
        }
        InstallScope::AllUsers => {
            LOCAL_MACHINE
                .create(&key_path)
                .map_err(|e| RegistryError::CreateKey {
                    key: key_path.clone(),
                    scope,
                    source: e.into(),
                })?
        }
    };

    key.set_string("Comments", "Installed with AppPorter")
        .map_err(|e| RegistryError::SetValue {
            key: key_path.clone(),
            value: "Comments",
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
        value: "DisplayIcon",
        source: e.into(),
    })?;
    key.set_string("DisplayName", &config.info.name)
        .map_err(|e| RegistryError::SetValue {
            key: key_path.clone(),
            value: "DisplayName",
            source: e.into(),
        })?;
    if let Some(version) = &config.info.version {
        key.set_string("DisplayVersion", version)
            .map_err(|e| RegistryError::SetValue {
                key: key_path.clone(),
                value: "DisplayVersion",
                source: e.into(),
            })?;
    }
    key.set_string("InstallLocation", contents_path.to_string_lossy())
        .map_err(|e| RegistryError::SetValue {
            key: key_path.clone(),
            value: "InstallLocation",
            source: e.into(),
        })?;
    key.set_u32("NoModify", 0)
        .map_err(|e| RegistryError::SetValue {
            key: key_path.clone(),
            value: "NoModify",
            source: e.into(),
        })?;
    key.set_u32("NoRemove", 0)
        .map_err(|e| RegistryError::SetValue {
            key: key_path.clone(),
            value: "NoRemove",
            source: e.into(),
        })?;
    key.set_u32("NoRepair", 0)
        .map_err(|e| RegistryError::SetValue {
            key: key_path.clone(),
            value: "NoRepair",
            source: e.into(),
        })?;
    if let Some(publisher) = &config.info.publisher {
        key.set_string("Publisher", publisher)
            .map_err(|e| RegistryError::SetValue {
                key: key_path.clone(),
                value: "Publisher",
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
        value: "UninstallString",
        source: e.into(),
    })?;
    Ok(())
}

pub(crate) fn remove(app_id: &str, install_scope: InstallScope) -> RegistryResult<()> {
    let key;

    match install_scope {
        InstallScope::CurrentUser => {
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
        InstallScope::AllUsers => {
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
