pub use inner::Preferences;

mod inner {
    use utils::config_file::ConfigFile;
    #[cfg(windows)]
    use utils::windows::system_info::get_system_drive_letter;

    use crate::prelude::*;

    #[derive(Debug, Serialize, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct Preferences {
        pub(crate) install_preferences: InstallPreferences,
    }

    #[async_trait]
    impl ConfigFile for Preferences {
        fn get_file_path() -> Result<PathBuf> {
            Ok(std::env::current_exe()?
                .parent()
                .ok_or_else(|| anyhow!("Failed to get parent directory of current executable"))?
                .join("preferences.json"))
        }
    }

    impl Default for Preferences {
        fn default() -> Self {
            Self {
                install_preferences: InstallPreferences {
                    #[cfg(windows)]
                    scope: Some(Scope::CurrentUser),
                    #[cfg(windows)]
                    all_users: InstallOptions {
                        install_path: Some({
                            PathBuf::from(get_system_drive_letter()).join("Program Files")
                        }),
                        desktop_shortcut: Some(false),
                        registry_key: None,
                        start_menu_shortcut: Some(true),
                        path_entries: Some(false),
                    },
                    #[cfg(windows)]
                    current_user: InstallOptions {
                        install_path: {
                            dirs::config_local_dir()
                                .map(|config_local_dir| config_local_dir.join("Programs"))
                        },
                        desktop_shortcut: Some(false),
                        registry_key: None,
                        start_menu_shortcut: Some(true),
                        path_entries: Some(false),
                    },
                },
            }
        }
    }

    #[derive(Debug, Serialize, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub(crate) struct InstallPreferences {
        #[cfg(windows)]
        pub(crate) scope: Option<Scope>,
        #[cfg(windows)]
        pub(crate) all_users: InstallOptions,
        #[cfg(windows)]
        pub(crate) current_user: InstallOptions,
    }

    #[cfg(windows)]
    #[derive(Debug, Clone, Serialize, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub(crate) struct InstallOptions {
        pub(crate) install_path: Option<PathBuf>,
        pub(crate) desktop_shortcut: Option<bool>,
        pub(crate) registry_key: Option<bool>,
        pub(crate) start_menu_shortcut: Option<bool>,
        pub(crate) path_entries: Option<bool>,
    }
}
