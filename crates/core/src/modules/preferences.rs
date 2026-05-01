pub use inner::Preferences;

mod inner {
    use utils::config_file::ConfigFile;
    #[cfg(windows)]
    use utils::windows::system_info::get_system_drive_letter;

    use crate::prelude::*;

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
    #[serde(default)]
    pub struct Preferences {
        pub(crate) install_preferences: DefaultInstallPreferences,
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
                    library_path: {
                        #[cfg(windows)]
                        {
                            PathBuf::from(format!(
                                r"{}:\{}",
                                get_system_drive_letter(),
                                "AppPorter-Library"
                            ))
                        }

                        #[cfg(not(windows))]
                        PathBuf::new()
                    },
                    #[cfg(windows)]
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
    pub(crate) struct DefaultInstallPreferences {
        pub(crate) library_path: PathBuf,
        #[cfg(windows)]
        pub(crate) scope: Scope,
        pub(crate) all_users: InstallOptions,
        pub(crate) current_user: InstallOptions,
    }

    #[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, Type, Copy)]
    #[serde(default)]
    pub(crate) struct InstallOptions {
        pub(crate) desktop_shortcut: bool,
        pub(crate) registry_key: bool,
        pub(crate) start_menu_shortcut: bool,
        pub(crate) path_entries: bool,
    }
}
