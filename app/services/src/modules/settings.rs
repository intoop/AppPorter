use app_porter_utils::{config_file::ConfigFile, env::Env};

use crate::{modules::integration, prelude::*};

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
    fn get_file_path() -> Result<PathBuf> {
        Ok(dirs::config_dir()
            .ok_or_else(|| err!("Failed to get config directory"))?
            .join("AppPorter")
            .join("settings.json"))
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
    pub async fn initialize() -> Result<()> {
        let mut settings = Settings::read().await?;
        let env = Env::read().await?;

        settings.run_as_admin = integration::elevate::check_run_as_admin(&env.user_sid)?;
        settings.context_menu = integration::context_menu::check_and_fix()?;

        settings.save().await?;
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
