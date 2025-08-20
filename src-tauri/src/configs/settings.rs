use crate::configs::{ConfigFile, env::Env};
use crate::core::{context_menu, startup};
use crate::library::InstallScope;
use crate::prelude::*;

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, TS)]
#[ts(export)]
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
    pub app_install: AppInstall,
    pub tool_install: ToolInstall,
}

#[async_trait::async_trait]
impl ConfigFile for Settings {
    fn get_file_path() -> Result<PathBuf> {
        Ok(dirs::config_dir()
            .ok_or_else(|| anyhow!("Failed to get config directory"))?
            .join("PackPorter")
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
            app_install: AppInstall {
                default_library: PathBuf::from(format!(
                    r"{}:\{}",
                    Env::default().system_drive_letter.to_string_lossy(),
                    "PackPorter-Library"
                )),
                install_scope: InstallScope::CurrentUser,
                all_users: AppInstallConfig {
                    create_desktop_shortcut: false,
                    create_registry_key: true,
                    create_start_menu_shortcut: true,
                    add_to_path: false,
                },
                current_user: AppInstallConfig {
                    create_desktop_shortcut: false,
                    create_registry_key: true,
                    create_start_menu_shortcut: true,
                    add_to_path: false,
                },
            },
            tool_install: ToolInstall {
                default_library: PathBuf::from(format!(
                    r"{}:\{}",
                    Env::default().system_drive_letter.to_string_lossy(),
                    "PackPorter-Library"
                )),
                install_scope: InstallScope::CurrentUser,
                all_users: ToolInstallConfig { add_to_path: false },
                current_user: ToolInstallConfig { add_to_path: false },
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

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(default)]
pub struct AppInstall {
    pub default_library: PathBuf,
    pub install_scope: InstallScope,
    pub all_users: AppInstallConfig,
    pub current_user: AppInstallConfig,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(default)]
pub struct AppInstallConfig {
    pub create_desktop_shortcut: bool,
    pub create_registry_key: bool,
    pub create_start_menu_shortcut: bool,
    pub add_to_path: bool,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(default)]
pub struct ToolInstall {
    pub default_library: PathBuf,
    pub install_scope: InstallScope,
    pub all_users: ToolInstallConfig,
    pub current_user: ToolInstallConfig,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(default)]
pub struct ToolInstallConfig {
    pub add_to_path: bool,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, TS)]
#[ts(export)]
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

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, TS)]
#[ts(export)]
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
