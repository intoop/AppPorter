pub use inner::Preferences;

mod inner {
    use utils::{config_file::ConfigFile, system_info::get_system_drive_letter};

    use crate::prelude::*;

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
    #[serde(default)]
    pub struct Preferences {
        pub install_preferences: DefaultInstallPreferences,
    }

    #[async_trait::async_trait]
    impl ConfigFile for Preferences {
        fn get_file_path() -> Result<PathBuf> {
            Ok(std::env::current_exe()?
                .parent()
                .ok_or(anyhow!(
                    "Failed to get parent directory of current executable"
                ))?
                .join("preferences.json"))
        }
    }

    impl Default for Preferences {
        fn default() -> Self {
            Self {
                install_preferences: DefaultInstallPreferences {
                    library_path: PathBuf::from(format!(
                        r"{}:\{}",
                        get_system_drive_letter(),
                        "AppPorter-Library"
                    )),
                    scope: Scope::CurrentUser,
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
    pub struct DefaultInstallPreferences {
        pub library_path: PathBuf,
        pub scope: Scope,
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
}
