pub use inner::Preferences;

mod inner {
    #[cfg(windows)]
    use utils::windows::system_info::get_system_drive_letter;
    use utils::{
        config_file::ConfigFile,
        error::{OptionUtilsError, UtilsError},
    };

    use crate::prelude::*;

    #[derive(Debug, Serialize, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct Preferences {
        pub(crate) install_preferences: InstallPreferences,
    }

    #[async_trait]
    impl ConfigFile for Preferences {
        fn get_file_path() -> utils::error::Result<PathBuf> {
            let exe_path = utils::error::MapUtilsError::unknown(std::env::current_exe())?;
            let exe_dir = OptionUtilsError::ok_code(
                exe_path.parent(),
                UtilsError::ExecutableDirectoryUnavailable,
            )?;

            Ok(exe_dir.join("preferences.json"))
        }
    }

    impl Default for Preferences {
        fn default() -> Self {
            Self {
                install_preferences: InstallPreferences {
                    #[cfg(windows)]
                    scope: Scope::CurrentUser,
                    #[cfg(windows)]
                    all_users: InstallOptions {
                        install_path: {
                            PathBuf::from(get_system_drive_letter()).join("AppPorter-Library")
                        },
                        desktop_shortcut: false,
                        registry_key: true,
                        start_menu_shortcut: true,
                        path_entries: false,
                    },
                    #[cfg(windows)]
                    current_user: InstallOptions {
                        install_path: {
                            dirs::config_local_dir()
                                .map(|config_local_dir| {
                                    config_local_dir.join("Programs").join("AppPorter-Library")
                                })
                                .unwrap_or_default()
                        },
                        desktop_shortcut: false,
                        registry_key: true,
                        start_menu_shortcut: true,
                        path_entries: false,
                    },
                },
            }
        }
    }

    #[derive(Debug, Serialize, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub(crate) struct InstallPreferences {
        #[cfg(windows)]
        pub(crate) scope: Scope,
        #[cfg(windows)]
        pub(crate) all_users: InstallOptions,
        #[cfg(windows)]
        pub(crate) current_user: InstallOptions,
    }

    #[cfg(windows)]
    #[derive(Debug, Clone, Serialize, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub(crate) struct InstallOptions {
        pub(crate) install_path: PathBuf,
        pub(crate) desktop_shortcut: bool,
        pub(crate) registry_key: bool,
        pub(crate) start_menu_shortcut: bool,
        pub(crate) path_entries: bool,
    }
}
