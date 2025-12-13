use std::{env, path::Path};

use windows_registry::{CURRENT_USER, LOCAL_MACHINE};

use crate::{
    core::library::{App, InstallScope},
    prelude::*,
};

pub(crate) fn registry_exists(app_id: &str, install_scope: &InstallScope) -> bool {
    match install_scope {
        InstallScope::CurrentUser => {
            let key = format!(
                r"Software\Microsoft\Windows\CurrentVersion\Uninstall\AppPorter {}",
                app_id
            );
            CURRENT_USER.open(&key).is_ok()
        }
        InstallScope::AllUsers => {
            let key = format!(
                r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\AppPorter {}",
                app_id
            );
            LOCAL_MACHINE.open(&key).is_ok()
        }
    }
}

pub(crate) fn backup_values(
    app_id: &str,
    install_scope: &InstallScope,
) -> Result<serde_json::Value> {
    use serde_json::json;

    let key_path = match install_scope {
        InstallScope::CurrentUser => {
            format!(
                r"Software\Microsoft\Windows\CurrentVersion\Uninstall\AppPorter {}",
                app_id
            )
        }
        InstallScope::AllUsers => {
            format!(
                r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\AppPorter {}",
                app_id
            )
        }
    };

    let key = match install_scope {
        InstallScope::CurrentUser => CURRENT_USER.open(&key_path)?,
        InstallScope::AllUsers => LOCAL_MACHINE.open(&key_path)?,
    };

    let mut values = serde_json::Map::new();

    if let Ok(v) = key.get_string("DisplayName") {
        values.insert("DisplayName".to_string(), json!(v));
    }
    if let Ok(v) = key.get_string("DisplayVersion") {
        values.insert("DisplayVersion".to_string(), json!(v));
    }
    if let Ok(v) = key.get_string("Publisher") {
        values.insert("Publisher".to_string(), json!(v));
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

pub(crate) fn create_entries(config: &App, contents_path: &Path) -> Result<()> {
    let key = match config.install_scope {
        InstallScope::CurrentUser => CURRENT_USER.create(format!(
            r"Software\Microsoft\Windows\CurrentVersion\Uninstall\AppPorter {}",
            config.id
        ))?,
        InstallScope::AllUsers => LOCAL_MACHINE.create(format!(
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\AppPorter {}",
            config.id
        ))?,
    };

    key.set_string("Comments", "Installed with AppPorter")?;
    key.set_string(
        "DisplayIcon",
        contents_path
            .join(&config.exe_path.clone().ok_or(err!("Missing exe_path"))?)
            .to_string_lossy(),
    )?;
    key.set_string("DisplayName", &config.info.name)?;
    if let Some(version) = &config.info.version {
        key.set_string("DisplayVersion", version)?;
    }
    key.set_string("InstallLocation", contents_path.to_string_lossy())?;
    key.set_u32("NoModify", 0)?;
    key.set_u32("NoRemove", 0)?;
    key.set_u32("NoRepair", 0)?;
    if let Some(publisher) = &config.info.publisher {
        key.set_string("Publisher", publisher)?;
    }
    key.set_string(
        "UninstallString",
        format!(
            "\"{}\" uninstall {}",
            env::current_exe()?.to_string_lossy(),
            config.id
        ),
    )?;
    Ok(())
}

pub(crate) fn remove_entries(app_id: &str, install_scope: &InstallScope) -> Result<()> {
    let key;

    match install_scope {
        InstallScope::CurrentUser => {
            key =
                format!(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\AppPorter {app_id}");
            if CURRENT_USER.open(&key).is_ok() {
                CURRENT_USER.remove_tree(&key)?;
            }
        }
        InstallScope::AllUsers => {
            key =
                format!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\AppPorter {app_id}");
            if LOCAL_MACHINE.open(&key).is_ok() {
                LOCAL_MACHINE.remove_tree(&key)?;
            }
        }
    }
    Ok(())
}
