use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
#[derive(Default)]
pub enum Scope {
    CurrentUser,
    #[default]
    AllUsers,
}
