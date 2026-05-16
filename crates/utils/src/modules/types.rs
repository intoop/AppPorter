use std::fmt::Display;

use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, Type)]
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
