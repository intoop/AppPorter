use crate::prelude::*;

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(default)]
pub(crate) struct Config {
    pub(crate) install_config: DefaultInstallConfig,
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

impl Config {
    pub(crate) async fn initialize() -> Result<()> {
        let mut config = Config::read().await?;
        let env = Env::read().await?;

        config.run_as_admin = config.check_run_as_admin(&env.user_sid)?;
        config.context_menu = integration::check_and_fix_context_menu()?;
        config.auto_startup = integration::check_and_fix_startup()?;

        config.save().await?;
        Ok(())
    }
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, Type)]
#[serde(default)]
pub(crate) struct DefaultInstallConfig {
    pub(crate) library_path: PathBuf,
    pub(crate) install_scope: InstallScope,
    pub(crate) all_users: InstallOptions,
    pub(crate) current_user: InstallOptions,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, Type)]
#[serde(default)]
pub(crate) struct InstallOptions {
    pub(crate) desktop_shortcut: bool,
    pub(crate) registry_key: bool,
    pub(crate) start_menu_shortcut: bool,
    pub(crate) path_entries: bool,
}
