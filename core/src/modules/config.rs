use app_porter_shared::types::InstallScope;
use app_porter_utils::{config_file::ConfigFile, env::Env};

use crate::prelude::*;

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(default)]
pub struct Config {
    pub install_config: DefaultInstallConfig,
}

#[async_trait::async_trait]
impl ConfigFile for Config {
    fn get_file_path() -> Result<PathBuf> {
        Ok(dirs::config_dir()
            .ok_or_else(|| err!("Failed to get config directory"))?
            .join("AppPorter")
            .join("config.json"))
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            install_config: DefaultInstallConfig {
                library_path: PathBuf::from(format!(
                    r"{}:\{}",
                    Env::default().system_drive_letter.to_string_lossy(),
                    "AppPorter-Library"
                )),
                install_scope: InstallScope::CurrentUser,
                all_users: InstallOptions {
                    desktop_shortcut: false,
                    registry_key: true,
                    start_menu_shortcut: true,
                    path_entries: false,
                },
                current_user: InstallOptions {
                    desktop_shortcut: false,
                    registry_key: true,
                    start_menu_shortcut: true,
                    path_entries: false,
                },
            },
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, Type)]
#[serde(default)]
pub struct DefaultInstallConfig {
    pub library_path: PathBuf,
    pub install_scope: InstallScope,
    pub all_users: InstallOptions,
    pub current_user: InstallOptions,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, Type, Copy)]
#[serde(default)]
pub struct InstallOptions {
    pub desktop_shortcut: bool,
    pub registry_key: bool,
    pub start_menu_shortcut: bool,
    pub path_entries: bool,
}
