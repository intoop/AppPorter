use crate::prelude::*;
use appporter_shared::config_file::ConfigFile;

#[derive(Debug, Serialize, Deserialize)]
pub struct Settings {
    pub first_run: bool,
    pub language: LanguageType,
    pub theme: ThemeType,
    pub minimize_to_tray_on_close: bool,
    pub context_menu: bool,
    pub auto_startup: bool,
    pub color: String,
}

impl ConfigFile for Settings {
    type Error = Error;

    #[tracing::instrument]
    fn get_file_path() -> Result<PathBuf> {
        let exe_path = std::env::current_exe()?;
        let exe_dir = exe_path.parent().code(Error::ExecutableDirectoryNotFound)?;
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
    #[tracing::instrument]
    pub fn initialize() -> Result<()> {
        let mut settings = Self::read()?;

        #[cfg(windows)]
        {
            settings.context_menu = crate::windows::context_menu::check_and_fix()?;
        }

        settings.save()?;
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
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

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum ThemeType {
    System,
    Light,
    Dark,
}
