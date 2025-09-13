use crate::library::{App, InstallScope};
use crate::prelude::*;
use std::{env, path::Path};
use windows_registry::{CURRENT_USER, LOCAL_MACHINE};

pub fn create_registry_entries(config: &App, contents_path: &Path) -> Result<()> {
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
            .join(&config.exe_path.clone().ok_or(anyhow!("Missing exe_path"))?)
            .to_string_lossy()
            .to_string(),
    )?;
    key.set_string("DisplayName", &config.info.name)?;
    if let Some(version) = &config.info.version {
        key.set_string("DisplayVersion", version)?;
    }
    key.set_string("InstallLocation", &contents_path.to_string_lossy())?;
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

pub fn remove_registry_entries(app_id: &str, install_scope: &InstallScope) -> Result<()> {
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
