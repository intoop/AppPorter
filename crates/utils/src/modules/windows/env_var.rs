use windows_registry::{CURRENT_USER, Key, LOCAL_MACHINE};

use crate::{prelude::*, windows::types::Scope};

#[tracing::instrument(err)]
pub fn read(scope: &Scope, var: &str) -> Result<String> {
    let key = resolve_scope(*scope)?;
    key.get_string(var).unknown()
}

#[tracing::instrument(skip(value), err)]
pub fn is_same(scope: &Scope, var: &str, value: &str) -> Result<bool> {
    Ok(read(scope, var)? == value)
}

#[tracing::instrument(skip(value), err)]
pub fn set(scope: &Scope, var: &str, value: &str) -> Result<()> {
    let key = resolve_scope(*scope)?;

    key.set_expand_string(var, value).unknown()?;

    Ok(())
}

#[tracing::instrument(err)]
pub fn delete(scope: &Scope, var: &str) -> Result<()> {
    let key = resolve_scope(*scope)?;
    key.remove_value(var).unknown()?;
    Ok(())
}

fn resolve_scope(scope: Scope) -> Result<Key> {
    Ok(match scope {
        Scope::CurrentUser => CURRENT_USER.create("Environment").unknown()?,
        Scope::AllUsers => {
            LOCAL_MACHINE
                .create(r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment")
                .unknown()?
        }
    })
}
