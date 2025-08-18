use crate::prelude::*;
use windows_registry::{CURRENT_USER, LOCAL_MACHINE};

pub fn add_to_path(path_entries: &[PathBuf], current_user_only: bool) -> Result<()> {
    let (key, path_key) = if current_user_only {
        (CURRENT_USER.create("Environment")?, "Path")
    } else {
        (
            LOCAL_MACHINE
                .create(r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment")?,
            "path",
        )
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

pub fn remove_from_path(path_entries: &[PathBuf], current_user_only: bool) -> Result<()> {
    let (key, path_key) = if current_user_only {
        (CURRENT_USER.create("Environment")?, "Path")
    } else {
        (
            LOCAL_MACHINE
                .create(r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment")?,
            "path",
        )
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
