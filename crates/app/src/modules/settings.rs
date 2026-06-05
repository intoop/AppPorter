#[cfg(windows)]
use utils::windows::system_info::get_user_sid;
use utils::{
    config_file::ConfigFile,
    error::{OptionUtilsError, UtilsError},
};

use crate::{modules::integration, prelude::*};

#[derive(Debug, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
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
    #[tracing::instrument(err)]
    fn get_file_path() -> utils::error::Result<PathBuf> {
        let exe_path = utils::error::MapUtilsError::unknown(std::env::current_exe())?;
        let exe_dir = OptionUtilsError::ok_code(
            exe_path.parent(),
            UtilsError::ExecutableDirectoryUnavailable,
        )?;
        Ok(exe_dir.join("settings.json"))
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
    #[tracing::instrument(err)]
    pub async fn initialize() -> Result<()> {
        let mut settings = Settings::read().await?;

        #[cfg(windows)]
        {
            settings.run_as_admin =
                integration::windows::elevate::check_run_as_admin(&get_user_sid().await?)?;
            settings.context_menu = integration::windows::context_menu::check_and_fix()?;
        }

        settings.save().await?;
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum LanguageType {
    En,
    ZhHans,
    ZhHant,
    Fr,
    De,
    Es,
    Ja,
    Ko,
    Ru,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ThemeType {
    System,
    Light,
    Dark,
}
