use appporter_shared::types::Scope;
use windows_registry::{CURRENT_USER, Key, LOCAL_MACHINE};

use crate::prelude::*;

pub fn read(scope: &Scope, var: &str) -> Result<String> {
    let key = resolve_scope(*scope)?;

    let value = key.get_string(var).with_context(|| {
        format!("Failed to read {var} Environment Variable value for {scope:?}")
    })?;

    Ok(value)
}

pub fn is_same(scope: &Scope, var: &str, value: &str) -> Result<bool> {
    Ok(read(scope, var)? == value)
}

pub fn set(scope: &Scope, var: &str, value: &str) -> Result<()> {
    let key = resolve_scope(*scope)?;

    key.set_expand_string(var, value)
        .with_context(|| format!("Failed to set {var} Environment Variable value for {scope:?}"))?;

    Ok(())
}

pub fn delete(scope: &Scope, var: &str) -> Result<()> {
    let key = resolve_scope(*scope)?;
    key.remove_value(var).with_context(|| {
        format!("Failed to delete {var} Environment Variable value for {scope:?}")
    })?;
    Ok(())
}

fn resolve_scope(scope: Scope) -> Result<Key> {
    Ok(match scope {
        Scope::CurrentUser => CURRENT_USER
            .create("Environment")
            .with_context(|| format!("Failed to open registry key for {scope:?}"))?,
        Scope::AllUsers => LOCAL_MACHINE
            .create(r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment")
            .with_context(|| format!("Failed to open registry key for {scope:?}"))?,
    })
}
