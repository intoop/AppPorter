use crate::prelude::*;
use uuid::Uuid;

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(default)]
pub struct LibraryPackage {
    pub library_path: PathBuf,
    pub package: Package,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(tag = "type", content = "content")]
#[serde(rename_all = "lowercase")]
pub enum Package {
    App(App),
    Tool(Tool),
}

impl Package {
    pub async fn new_app() -> Result<Package> {
        let mut app = Package::App(App::default());
        app.refresh().await?;
        Ok(app)
    }

    pub async fn new_tool() -> Result<Package> {
        let mut tool = Package::Tool(Tool::default());
        tool.refresh().await?;
        Ok(tool)
    }

    pub fn as_item(&self) -> &dyn PackageItem {
        match self {
            Package::App(app) => app,
            Package::Tool(tool) => tool,
        }
    }

    pub async fn refresh(&mut self) -> Result<()> {
        match self {
            Package::App(app) => {
                if app.id.is_empty() {
                    app.id = Uuid::new_v4().to_string();
                }
                if app.timestamp_add.is_empty() {
                    app.timestamp_add = chrono::Utc::now().to_rfc3339();
                }
                app.timestamp_update = chrono::Utc::now().to_rfc3339();
            }
            Package::Tool(tool) => {
                if tool.id.is_empty() {
                    tool.id = Uuid::new_v4().to_string();
                }
                if tool.timestamp_add.is_empty() {
                    tool.timestamp_add = chrono::Utc::now().to_rfc3339();
                }
                tool.timestamp_update = chrono::Utc::now().to_rfc3339();
            }
        }
        Ok(())
    }
}

impl Default for Package {
    fn default() -> Self {
        Package::App(App::default())
    }
}

pub trait PackageItem {
    fn id(&self) -> &str;
    fn url(&self) -> &str;
    fn timestamp_add(&self) -> &str;
    fn timestamp_update(&self) -> &str;
    fn archive_password(&self) -> &Option<String>;
}

macro_rules! impl_package_item {
    ($type:ty) => {
        impl PackageItem for $type {
            fn id(&self) -> &str {
                &self.id
            }

            fn url(&self) -> &str {
                &self.url
            }

            fn timestamp_add(&self) -> &str {
                &self.timestamp_add
            }

            fn timestamp_update(&self) -> &str {
                &self.timestamp_update
            }

            fn archive_password(&self) -> &Option<String> {
                &self.archive_password
            }
        }
    };
}

impl_package_item!(App);
impl_package_item!(Tool);

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(default)]
pub struct App {
    pub id: String,
    pub timestamp_add: String,
    pub timestamp_update: String,
    pub url: String,
    pub archive_password: Option<String>,
    pub exe_path: PathBuf,

    pub install_scope: InstallScope,
    pub info: AppInfo,
    pub config: AppConfig,
    pub validation_status: AppValidationStatus,
    pub update_status: UpdateStatus,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(default)]
pub struct AppInfo {
    pub name: String,
    pub icon: String,
    pub publisher: String,
    pub version: String,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(default)]
pub struct AppConfig {
    pub custom_icon: bool,
    pub desktop_shortcut: bool,
    pub start_menu_shortcut: bool,
    pub registry_key: bool,
    pub path_entries: Option<Vec<PathBuf>>,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(default)]
pub struct AppValidationStatus {
    pub files_exist: bool,
    pub registry_exist: bool,
    pub path_entries_exist: bool,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(default)]
pub struct Tool {
    pub id: String,
    pub timestamp_add: String,
    pub timestamp_update: String,
    pub url: String,
    pub archive_password: Option<String>,

    pub install_scope: InstallScope,
    pub info: ToolInfo,
    pub config: ToolConfig,
    pub validation_status: ToolValidationStatus,
    pub update_status: UpdateStatus,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(default)]
pub struct ToolInfo {
    pub name: String,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(default)]
pub struct ToolConfig {
    pub custom_icon: bool,
    pub path_entries: Option<Vec<PathBuf>>,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(default)]
pub struct ToolValidationStatus {
    pub files_exist: bool,
    pub path_entries_exist: bool,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(default)]
pub struct UpdateStatus {
    pub update_available: bool,
    pub last_final_url: String,
    pub last_etag: String,
    pub last_modify: String,
    pub last_check: String,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "lowercase")]
pub enum InstallScope {
    CurrentUser,
    AllUsers,
}

impl Default for InstallScope {
    fn default() -> Self {
        Self::AllUsers
    }
}
