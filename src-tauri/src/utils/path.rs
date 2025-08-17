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

    let filtered_entries: Vec<&str> = current_path
        .split(';')
        .filter(|p| {
            !path_entries
                .iter()
                .any(|entry| entry.to_string_lossy() == *p)
        })
        .collect();

    let mut entries_to_add = "".to_owned();

    filtered_entries
        .iter()
        .map(|entry| format!("{};{}", entries_to_add, entry));

    entries_to_add = format!("{current_path};{entries_to_add}",);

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

    let filtered_entries: Vec<&str> = current_path
        .split(';')
        .filter(|p| {
            !path_entries
                .iter()
                .any(|entry| entry.to_string_lossy() == *p)
        })
        .collect();

    let mut entries_to_add = "".to_owned();

    filtered_entries
        .iter()
        .map(|entry| format!("{};{}", entries_to_add, entry));

    entries_to_add = format!("{current_path};{entries_to_add}",);

    key.set_expand_string(path_key, entries_to_add)?;
    Ok(())
}
