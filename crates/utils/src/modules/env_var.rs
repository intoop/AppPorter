use appporter_shared::types::Scope;
use windows_registry::{CURRENT_USER, Key, LOCAL_MACHINE};

use crate::prelude::*;

#[derive(Debug, Error)]
pub enum EnvVarError {
    #[error("Failed to open registry key for {scope:?}")]
    OpenKey {
        scope: Scope,
        #[source]
        source: anyhow::Error,
    },
    #[error("Failed to read PATH Environment Variable value for {scope:?}")]
    ReadValue {
        scope: Scope,
        #[source]
        source: anyhow::Error,
    },
    #[error("Failed to set PATH Environment Variable value for {scope:?}")]
    SetValue {
        scope: Scope,
        #[source]
        source: anyhow::Error,
    },
    #[error("Failed to delete Environment Variable value for {scope:?}")]
    DeleteValue {
        scope: Scope,
        #[source]
        source: anyhow::Error,
    },
}

pub type EnvVarResult<T> = Result<T, EnvVarError>;

pub fn read(scope: &Scope, var: &str) -> EnvVarResult<String> {
    let key = resolve_scope(*scope)?;

    let value = key
        .get_string(var)
        .map_err(|source| EnvVarError::ReadValue {
            scope: *scope,
            source: source.into(),
        })?;

    Ok(value)
}

pub fn is_same(scope: &Scope, var: &str, value: &str) -> EnvVarResult<bool> {
    Ok(read(scope, var)? == value)
}

pub fn set(scope: &Scope, var: &str, value: &str) -> EnvVarResult<()> {
    let key = resolve_scope(*scope)?;

    key.set_expand_string(var, value)
        .map_err(|source| EnvVarError::SetValue {
            scope: *scope,
            source: source.into(),
        })?;

    Ok(())
}

pub fn delete(scope: &Scope, var: &str) -> EnvVarResult<()> {
    let key = resolve_scope(*scope)?;
    key.remove_value(var)
        .map_err(|source| EnvVarError::DeleteValue {
            scope: *scope,
            source: source.into(),
        })?;
    Ok(())
}

fn resolve_scope(scope: Scope) -> EnvVarResult<Key> {
    Ok(match scope {
        Scope::CurrentUser => {
            CURRENT_USER
                .create("Environment")
                .map_err(|source| EnvVarError::OpenKey {
                    scope,
                    source: source.into(),
                })?
        }
        Scope::AllUsers => LOCAL_MACHINE
            .create(r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment")
            .map_err(|source| EnvVarError::OpenKey {
                scope,
                source: source.into(),
            })?,
    })
}
