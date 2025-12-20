use app_porter_shared::types::InstallScope;
use windows_registry::{CURRENT_USER, LOCAL_MACHINE};

use crate::prelude::*;

pub fn is_exist(path_entries: &[PathBuf], install_scope: &InstallScope) -> Result<bool> {
    let (key, path_key) = match install_scope {
        InstallScope::CurrentUser => (CURRENT_USER.create("Environment")?, "Path"),
        InstallScope::AllUsers => (
            LOCAL_MACHINE
                .create(r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment")?,
            "path",
        ),
    };

    let current_path = key.get_string(path_key)?;

    let all_in_path = path_entries.iter().all(|entry| {
        current_path
            .split(';')
            .any(|p| p.trim() == entry.to_string_lossy().trim())
    });

    Ok(all_in_path)
}

pub fn add(path_entries: &[PathBuf], install_scope: &InstallScope) -> Result<()> {
    let (key, path_key) = match install_scope {
        InstallScope::CurrentUser => (CURRENT_USER.create("Environment")?, "Path"),
        InstallScope::AllUsers => (
            LOCAL_MACHINE
                .create(r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment")?,
            "path",
        ),
    };

    let current_path = key.get_string(path_key)?;

    let filtered_entries = current_path
        .split(';')
        .filter(|p| {
            !path_entries
                .iter()
                .any(|entry| entry.to_string_lossy().trim() == p.trim())
        })
        .collect::<Vec<_>>()
        .join(";");

    let new_entries = path_entries
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join(";");

    let entries_to_add = format!("{filtered_entries};{new_entries}");

    key.set_expand_string(path_key, entries_to_add)?;

    Ok(())
}

pub fn remove(path_entries: &[PathBuf], install_scope: &InstallScope) -> Result<()> {
    let (key, path_key) = match install_scope {
        InstallScope::CurrentUser => (CURRENT_USER.create("Environment")?, "Path"),
        InstallScope::AllUsers => (
            LOCAL_MACHINE
                .create(r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment")?,
            "path",
        ),
    };

    let current_path = key.get_string(path_key)?;

    let filtered_entries = current_path
        .split(';')
        .filter(|p| {
            !path_entries
                .iter()
                .any(|entry| entry.to_string_lossy().trim() == p.trim())
        })
        .collect::<Vec<_>>()
        .join(";");

    key.set_expand_string(path_key, filtered_entries)?;

    Ok(())
}
