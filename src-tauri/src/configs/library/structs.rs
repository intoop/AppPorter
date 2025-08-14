use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use ts_rs::TS;

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(default)]
pub struct Library {
    pub apps: Vec<App>,
    pub tools: Vec<Tool>,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(tag = "type", content = "content")]
#[serde(rename_all = "lowercase")]
pub enum Item {
    App(App),
    Tool(Tool),
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS, FromRow)]
#[ts(export)]
#[serde(default)]
pub struct App {
    pub id: String,
    pub timestamp_add: String,
    pub timestamp_update: String,
    pub installed: bool,
    pub url: String,
    pub archive_password: Option<String>,

    #[sqlx(flatten)]
    pub details: AppDetails,
    #[sqlx(flatten)]
    pub validation_status: AppValidationStatus,
    #[sqlx(flatten)]
    pub update_status: UpdateStatus,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS, FromRow)]
#[ts(export)]
#[serde(default)]
pub struct AppDetails {
    pub current_user_only: bool,
    #[sqlx(flatten)]
    pub info: AppInfo,
    #[sqlx(flatten)]
    pub config: AppConfig,
    #[sqlx(flatten)]
    pub path: AppPath,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS, FromRow)]
#[ts(export)]
#[serde(default)]
pub struct AppInfo {
    pub name: String,
    pub icon: String,
    pub publisher: String,
    pub version: String,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS, FromRow)]
#[ts(export)]
#[serde(default)]
pub struct AppConfig {
    pub custom_icon: bool,
    pub create_desktop_shortcut: bool,
    pub create_start_menu_shortcut: bool,
    pub create_registry_key: bool,
    pub add_to_path: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS, FromRow)]
#[ts(export)]
#[serde(default)]
pub struct AppPath {
    pub install_path: String,
    pub full_path: String,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS, FromRow)]
#[ts(export)]
#[serde(default)]
pub struct AppValidationStatus {
    pub file_exists: bool,
    pub registry_valid: bool,
    pub path_exists: bool,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS, FromRow)]
#[ts(export)]
#[serde(default)]
pub struct Tool {
    pub id: String,
    pub timestamp_add: String,
    pub timestamp_update: String,
    pub installed: bool,
    pub url: String,
    pub archive_password: Option<String>,

    #[sqlx(flatten)]
    pub details: ToolDetails,
    #[sqlx(flatten)]
    pub validation_status: ToolValidationStatus,
    #[sqlx(flatten)]
    pub update_status: UpdateStatus,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS, FromRow)]
#[ts(export)]
#[serde(default)]
pub struct ToolDetails {
    #[sqlx(flatten)]
    pub info: ToolInfo,
    #[sqlx(flatten)]
    pub config: ToolConfig,
    #[sqlx(flatten)]
    pub path: ToolPath,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS, FromRow)]
#[ts(export)]
#[serde(default)]
pub struct ToolInfo {
    pub name: String,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS, FromRow)]
#[ts(export)]
#[serde(default)]
pub struct ToolConfig {
    pub add_to_path: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS, FromRow)]
#[ts(export)]
#[serde(default)]
pub struct ToolPath {
    pub install_path: String,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS, FromRow)]
#[ts(export)]
#[serde(default)]
pub struct ToolValidationStatus {
    pub file_exists: bool,
    pub path_exists: bool,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS, FromRow)]
#[ts(export)]
#[serde(default)]
pub struct UpdateStatus {
    pub update_available: bool,
    pub last_final_url: String,
    pub last_etag: String,
    pub last_modify: String,
    pub last_check: String,
}
