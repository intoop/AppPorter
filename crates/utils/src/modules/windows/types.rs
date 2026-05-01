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
