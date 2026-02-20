use std::fmt::Display;

use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Copy)]
#[serde(rename_all = "snake_case")]
#[derive(Default)]
pub enum Scope {
    CurrentUser,
    #[default]
    AllUsers,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, Type, Copy)]
#[serde(rename_all = "snake_case")]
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
