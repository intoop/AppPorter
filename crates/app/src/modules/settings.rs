use crate::prelude::*;
use appporter_utils::{
    config_file::ConfigFile,
    error::{Error, OptionError},
};

#[derive(Debug, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub first_run: bool,
    pub language: LanguageType,
    pub theme: ThemeType,
    pub minimize_to_tray_on_close: bool,
    pub context_menu: bool,
    pub auto_startup: bool,
    pub color: String,
}

#[async_trait::async_trait]
impl ConfigFile for Settings {
    #[tracing::instrument(err)]
    fn get_file_path() -> appporter_utils::error::Result<PathBuf> {
        let exe_path = appporter_utils::error::MapError::unknown(std::env::current_exe())?;
        let exe_dir =
            OptionError::ok_code(exe_path.parent(), Error::ExecutableDirectoryUnavailable)?;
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
        }
    }
}

impl Settings {
    #[tracing::instrument(err)]
    pub async fn initialize() -> Result<()> {
        let mut settings = Self::read().await?;

        #[cfg(windows)]
        {
            settings.context_menu = crate::windows::context_menu::check_and_fix()?;
        }

        settings.save().await?;
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, specta::Type)]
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

#[derive(Debug, Clone, Copy, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum ThemeType {
    System,
    Light,
    Dark,
}
