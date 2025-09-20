use serde::de::DeserializeOwned;

use crate::app::{context_menu, startup};
use crate::core::Env;
use crate::core::library::InstallScope;
use crate::prelude::*;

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
    pub install_config: DefaultInstallConfig,
}

#[async_trait::async_trait]
impl ConfigFile for Settings {
    fn get_file_path() -> Result<PathBuf> {
        Ok(dirs::config_dir()
            .ok_or_else(|| err!("Failed to get config directory"))?
            .join("AppPorter")
            .join("Settings.json"))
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

impl Settings {
    pub async fn initialize() -> Result<()> {
        let mut settings = Settings::read().await?;
        let env = Env::read().await?;

        settings.run_as_admin = settings.check_run_as_admin(&env.user_sid)?;
        settings.context_menu = context_menu::check_and_fix_context_menu()?;
        settings.auto_startup = startup::check_and_fix_startup()?;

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

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, Type)]
#[serde(default)]
pub struct DefaultInstallConfig {
    pub library_path: PathBuf,
    pub install_scope: InstallScope,
    pub all_users: InstallOptions,
    pub current_user: InstallOptions,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, Type)]
#[serde(default)]
pub struct InstallOptions {
    pub desktop_shortcut: bool,
    pub registry_key: bool,
    pub start_menu_shortcut: bool,
    pub path_entries: bool,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "lowercase")]
pub enum LanguageType {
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

impl Default for LanguageType {
    fn default() -> Self {
        Self::En
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "lowercase")]
pub enum ThemeType {
    System,
    Light,
    Dark,
}

impl Default for ThemeType {
    fn default() -> Self {
        Self::System
    }
}

#[command(async)]
#[specta]
pub async fn read_settings() -> Result<Settings> {
    Settings::read().await
}

#[command(async)]
#[specta]
pub async fn save_settings(settings: Settings) -> Result<()> {
    settings.save().await
}

#[async_trait::async_trait]
pub trait ConfigFile: DeserializeOwned + Serialize + Default + Clone + Send + 'static {
    fn get_file_path() -> Result<PathBuf>;

    async fn create_default() -> Result<Self> {
        let default_config = Self::default();
        let config_path = Self::get_file_path()?;

        if let Some(parent) = config_path.parent() {
            fs::create_dir_all(parent).await?;
        }

        fs::write(&config_path, serde_json::to_string_pretty(&default_config)?).await?;
        Ok(default_config)
    }

    async fn read() -> Result<Self> {
        let config_path = Self::get_file_path()?;

        if !fs::try_exists(&config_path).await? {
            return Self::create_default().await;
        }

        let content = fs::read_to_string(&config_path).await?;
        Ok(serde_json::from_str(&content)?)
    }

    async fn save(&self) -> Result<()> {
        let config_path = Self::get_file_path()?;
        fs::write(&config_path, serde_json::to_string_pretty(&self)?).await?;
        Ok(())
    }
}
