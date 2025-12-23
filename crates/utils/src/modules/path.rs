use app_porter_shared::types::InstallScope;
use windows_registry::{CURRENT_USER, LOCAL_MACHINE};

use crate::prelude::*;

#[derive(Debug, Error)]
pub enum PathEnvError {
    #[error("Failed to open registry key for {scope}")]
    OpenKey {
        scope: &'static str,
        #[source]
        source: anyhow::Error,
    },
    #[error("Failed to read PATH value for {scope}")]
    ReadPath {
        scope: &'static str,
        #[source]
        source: anyhow::Error,
    },
    #[error("Failed to write PATH value for {scope}")]
    WritePath {
        scope: &'static str,
        #[source]
        source: anyhow::Error,
    },
}

pub type PathEnvResult<T> = Result<T, PathEnvError>;

pub fn is_exist(path_entries: &[PathBuf], install_scope: &InstallScope) -> PathEnvResult<bool> {
    let (key, path_key, scope) = match install_scope {
        InstallScope::CurrentUser => (
            CURRENT_USER
                .create("Environment")
                .map_err(|source| PathEnvError::OpenKey {
                    scope: "current_user",
                    source: source.into(),
                })?,
            "Path",
            "current_user",
        ),
        InstallScope::AllUsers => (
            LOCAL_MACHINE
                .create(r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment")
                .map_err(|source| PathEnvError::OpenKey {
                    scope: "all_users",
                    source: source.into(),
                })?,
            "path",
            "all_users",
        ),
    };

    let current_path = key
        .get_string(path_key)
        .map_err(|source| PathEnvError::ReadPath {
            scope,
            source: source.into(),
        })?;

    let all_in_path = path_entries.iter().all(|entry| {
        current_path
            .split(';')
            .any(|p| p.trim() == entry.to_string_lossy().trim())
    });

    Ok(all_in_path)
}

pub fn add(path_entries: &[PathBuf], install_scope: &InstallScope) -> PathEnvResult<()> {
    let (key, path_key, scope) = match install_scope {
        InstallScope::CurrentUser => (
            CURRENT_USER
                .create("Environment")
                .map_err(|source| PathEnvError::OpenKey {
                    scope: "current_user",
                    source: source.into(),
                })?,
            "Path",
            "current_user",
        ),
        InstallScope::AllUsers => (
            LOCAL_MACHINE
                .create(r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment")
                .map_err(|source| PathEnvError::OpenKey {
                    scope: "all_users",
                    source: source.into(),
                })?,
            "path",
            "all_users",
        ),
    };

    let current_path = key
        .get_string(path_key)
        .map_err(|source| PathEnvError::ReadPath {
            scope,
            source: source.into(),
        })?;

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

    key.set_expand_string(path_key, entries_to_add)
        .map_err(|source| PathEnvError::WritePath {
            scope,
            source: source.into(),
        })?;

    Ok(())
}

pub fn remove(path_entries: &[PathBuf], install_scope: &InstallScope) -> PathEnvResult<()> {
    let (key, path_key, scope) = match install_scope {
        InstallScope::CurrentUser => (
            CURRENT_USER
                .create("Environment")
                .map_err(|source| PathEnvError::OpenKey {
                    scope: "current_user",
                    source: source.into(),
                })?,
            "Path",
            "current_user",
        ),
        InstallScope::AllUsers => (
            LOCAL_MACHINE
                .create(r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment")
                .map_err(|source| PathEnvError::OpenKey {
                    scope: "all_users",
                    source: source.into(),
                })?,
            "path",
            "all_users",
        ),
    };

    let current_path = key
        .get_string(path_key)
        .map_err(|source| PathEnvError::ReadPath {
            scope,
            source: source.into(),
        })?;

    let filtered_entries = current_path
        .split(';')
        .filter(|p| {
            !path_entries
                .iter()
                .any(|entry| entry.to_string_lossy().trim() == p.trim())
        })
        .collect::<Vec<_>>()
        .join(";");

    key.set_expand_string(path_key, filtered_entries)
        .map_err(|source| PathEnvError::WritePath {
            scope,
            source: source.into(),
        })?;

    Ok(())
}
