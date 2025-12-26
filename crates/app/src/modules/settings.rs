use app_porter_utils::{config_file::ConfigFile, env::Env};

use crate::{
    modules::integration::{self, context_menu::ContextMenuError, elevate::ElevateError},
    prelude::*,
};

#[derive(Debug, Error)]
pub enum SettingsError {
    #[error("Failed to get config directory")]
    NoConfigDir,
    #[error("Failed to read settings")]
    ReadSettings(#[source] app_porter_utils::config_file::ConfigFileError),
    #[error("Failed to read environment")]
    ReadEnv(#[source] app_porter_utils::env::EnvError),
    #[error("Failed to check run as admin")]
    CheckRunAsAdmin(#[source] ElevateError),
    #[error("Failed to check context menu")]
    CheckContextMenu(#[source] ContextMenuError),
    #[error("Failed to save settings")]
    SaveSettings(#[source] app_porter_utils::config_file::ConfigFileError),
}

pub type SettingsResult<T> = Result<T, SettingsError>;

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(default)]
pub struct Settings {
    pub first_run: bool,
    pub language: LanguageType,
    pub theme: ThemeType,
    pub minimize_to_tray_on_close: bool,
    pub context_menu: bool,
    pub auto_startup: bool,
    pub color: String,
    pub run_as_admin: bool,
}

#[async_trait::async_trait]
impl ConfigFile for Settings {
    fn get_file_path() -> Result<PathBuf, app_porter_utils::config_file::ConfigFileError> {
        let config_dir = dirs::config_dir().ok_or_else(|| {
            app_porter_utils::config_file::ConfigFileError::CreateDir {
                path: PathBuf::from("AppPorter"),
                source: std::io::Error::new(
                    std::io::ErrorKind::NotFound,
                    "Config directory not available",
                ),
            }
        })?;
        Ok(config_dir.join("AppPorter").join("settings.json"))
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            first_run: true,
            language: LanguageType::En,
            theme: ThemeType::System,
            context_menu: true,
            auto_startup: false,
            color: String::new(),
            minimize_to_tray_on_close: false,
            run_as_admin: false,
        }
    }
}

impl Settings {
    pub async fn initialize() -> SettingsResult<()> {
        let mut settings = Settings::read()
            .await
            .map_err(SettingsError::ReadSettings)?;
        let env = Env::read().await.map_err(SettingsError::ReadEnv)?;

        settings.run_as_admin = integration::elevate::check_run_as_admin(&env.user_sid)
            .map_err(SettingsError::CheckRunAsAdmin)?;
        settings.context_menu =
            integration::context_menu::check_and_fix().map_err(SettingsError::CheckContextMenu)?;

        settings.save().await.map_err(SettingsError::SaveSettings)?;
        Ok(())
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Copy)]
#[serde(rename_all = "lowercase")]
#[derive(Default)]
pub enum LanguageType {
    #[default]
    En,
    #[serde(rename = "zh-hans")]
    ZhHans,
    #[serde(rename = "zh-hant")]
    ZhHant,
    Fr,
    De,
    Es,
    Ja,
    Ko,
    Ru,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Copy)]
#[serde(rename_all = "lowercase")]
#[derive(Default)]
pub enum ThemeType {
    #[default]
    System,
    Light,
    Dark,
}
