use anyhow::Result;
use std::path::PathBuf;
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

    let filtered_entries: Vec<&PathBuf> = path_entries
        .iter()
        .filter(|p| current_path != p.to_string_lossy())
        .collect();

    let mut entries_to_add = "".to_owned();

    filtered_entries
        .iter()
        .map(|entry| format!("{};{}", entries_to_add, entry.to_string_lossy()));

    entries_to_add = format!("{current_path};{entries_to_add}",);

    key.set_expand_string(path_key, entries_to_add)?;

    Ok(())
}

pub fn remove_from_path(path_to_remove: &str, current_user_only: bool) -> Result<()> {
    if current_user_only {
        let key = CURRENT_USER.create("Environment")?;
        if let Ok(current_path) = key.get_string("Path") {
            let new_path = current_path
                .split(';')
                .filter(|p| p.trim() != path_to_remove.trim())
                .collect::<Vec<&str>>()
                .join(";");

            key.set_expand_string("Path", new_path)?;
        }
    } else {
        let key = LOCAL_MACHINE
            .create(r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment")?;
        if let Ok(current_path) = key.get_string("path") {
            let new_path = current_path
                .split(';')
                .filter(|p| p.trim() != path_to_remove.trim())
                .collect::<Vec<&str>>()
                .join(";");

            key.set_expand_string("path", new_path)?;
        }
    }
    Ok(())
}
