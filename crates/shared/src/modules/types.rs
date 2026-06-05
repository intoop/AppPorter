use std::fmt::Display;

use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ExecutableType {
    #[default]
    Gui,
    Cli,
}

impl Display for ExecutableType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ExecutableType::Gui => write!(f, "gui"),
            ExecutableType::Cli => write!(f, "cli"),
        }
    }
}

#[cfg(windows)]
#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum Scope {
    CurrentUser,
    AllUsers,
}
