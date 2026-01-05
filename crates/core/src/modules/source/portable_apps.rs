use appporter_utils::validation::InstallSource;
use async_trait::async_trait;

use crate::{
    modules::source::{InstallOperation, Source},
    prelude::*,
    transaction::{Archive, Dir, Registry, RegistryKeyPath, Shortcut, ShortcutPath},
};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub(crate) struct PortableApps {
    pub lib_app: LibraryApp,
    pub source: InstallSource,
}

#[async_trait]
impl Source for PortableApps {
    fn install(&self) -> InstallOperation {
        let mut tasks = Vec::new();

        tasks.push(
            Dir::Delete {
                path: self.lib_app.temp_path.clone(),
            }
            .into(),
        );

        match &self.source {
            InstallSource::Executable(path) => {
                if let Some(file_name) = path.file_name() {
                    tasks.push(
                        Dir::Copy {
                            from: path.clone(),
                            to: self.lib_app.temp_path.join(file_name),
                        }
                        .into(),
                    );
                }
            }
            InstallSource::Archive(config) => {
                tasks.push(
                    Archive::Extract {
                        archive_path: config.path.clone(),
                        destination_path: self.lib_app.temp_path.clone(),
                        password: self.lib_app.app.archive_password.clone(),
                    }
                    .into(),
                );
            }
            InstallSource::Folder(config) => {
                tasks.push(
                    Dir::Copy {
                        from: PathBuf::from(&config.path),
                        to: self.lib_app.temp_path.clone(),
                    }
                    .into(),
                );
            }
        }

        tasks.push(
            Dir::Move {
                from: self.lib_app.temp_path.clone(),
                to: self.lib_app.contents_path.clone(),
            }
            .into(),
        );

        if let Some(exe_path) = &self.lib_app.app.exe_path {
            let target_path = self.lib_app.contents_path.join(exe_path);

            if self.lib_app.app.config.desktop_shortcut {
                tasks.push(
                    Shortcut::Create {
                        shortcut_dir_path: ShortcutPath::Desktop,
                        shortcut_name: self.lib_app.app.info.name.clone(),
                        shortcut_icon_path: None,
                        target_path: target_path.clone(),
                    }
                    .into(),
                );
            }

            if self.lib_app.app.config.start_menu_shortcut {
                tasks.push(
                    Shortcut::Create {
                        shortcut_dir_path: ShortcutPath::StartMenu {
                            scope: self.lib_app.app.scope,
                            id: self.lib_app.app.id.clone(),
                        },
                        shortcut_name: self.lib_app.app.info.name.clone(),
                        shortcut_icon_path: None,
                        target_path: target_path.clone(),
                    }
                    .into(),
                );
            }

            if self.lib_app.app.config.registry_key {
                let mut values = vec![
                    (
                        "Comments".to_string(),
                        "Installed with AppPorter".to_string(),
                    ),
                    (
                        "DisplayIcon".to_string(),
                        target_path.to_string_lossy().into_owned(),
                    ),
                    (
                        "DisplayName".to_string(),
                        self.lib_app.app.info.name.clone(),
                    ),
                    (
                        "InstallLocation".to_string(),
                        self.lib_app.contents_path.to_string_lossy().into_owned(),
                    ),
                    ("NoModify".to_string(), "0".to_string()),
                    ("NoRemove".to_string(), "0".to_string()),
                    ("NoRepair".to_string(), "0".to_string()),
                ];

                if let Some(version) = &self.lib_app.app.info.version {
                    values.push(("DisplayVersion".to_string(), version.clone()));
                }

                if let Some(publisher) = &self.lib_app.app.info.publisher {
                    values.push(("Publisher".to_string(), publisher.clone()));
                }

                if let Ok(current_exe) = std::env::current_exe() {
                    values.push((
                        "UninstallString".to_string(),
                        format!(
                            "\"{}\" uninstall {}",
                            current_exe.to_string_lossy(),
                            self.lib_app.app.id
                        ),
                    ));
                }

                tasks.push(
                    Registry::Create {
                        key_path: RegistryKeyPath::Uninstall {
                            scope: self.lib_app.app.scope,
                            name: format!("AppPorter {}", self.lib_app.app.id),
                        },
                        value: values,
                    }
                    .into(),
                );
            }
        }

        InstallOperation { tasks }
    }
}
