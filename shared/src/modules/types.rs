use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Copy)]
#[serde(rename_all = "snake_case")]
#[derive(Default)]
pub enum InstallScope {
    CurrentUser,
    #[default]
    AllUsers,
}
