use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug, Type)]
#[serde(rename_all = "camelCase")]
#[derive(Default)]
pub enum Scope {
    CurrentUser,
    #[default]
    AllUsers,
}
