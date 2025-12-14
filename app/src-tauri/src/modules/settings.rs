use serde::de::DeserializeOwned;

use crate::{
    app::integration,
    core::{library::InstallScope, utils::Env},
    prelude::*,
};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(default)]
pub(crate) struct Settings {
    pub(crate) first_run: bool,
    pub(crate) language: LanguageType,
    pub(crate) theme: ThemeType,
    pub(crate) minimize_to_tray_on_close: bool,
    pub(crate) context_menu: bool,
    pub(crate) auto_startup: bool,
    pub(crate) color: String,
    pub(crate) run_as_admin: bool,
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
    pub(crate) async fn initialize() -> Result<()> {
        let mut settings = Settings::read().await?;
        let env = Env::read().await?;

        settings.run_as_admin = settings.check_run_as_admin(&env.user_sid)?;
        settings.context_menu = integration::check_and_fix_context_menu()?;
        settings.auto_startup = integration::check_and_fix_startup()?;

        settings.save().await?;
        Ok(())
    }

    fn check_run_as_admin(&self, user_sid: &str) -> Result<bool> {
        let registry_path = format!(
            r"{user_sid}\Software\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Layers"
        );
        let exe_path = std::env::current_exe()?.to_string_lossy().to_string();

        Ok(windows_registry::USERS
            .open(registry_path)?
            .get_string(exe_path)
            .is_ok_and(|value| value.contains("RUNASADMIN")))
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "lowercase")]
#[derive(Default)]
pub(crate) enum LanguageType {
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

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "lowercase")]
#[derive(Default)]
pub(crate) enum ThemeType {
    #[default]
    System,
    Light,
    Dark,
}

#[command(async)]
#[specta]
pub(crate) async fn read_settings() -> Result<Settings> {
    Settings::read().await
}

#[command(async)]
#[specta]
pub(crate) async fn save_settings(settings: Settings) -> Result<()> {
    settings.save().await
}
