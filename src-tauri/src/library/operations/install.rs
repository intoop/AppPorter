use crate::operations::extract_archive_files;
use crate::prelude::*;
use crate::utils::*;
use mslnk::ShellLink;
use tauri::{AppHandle, Emitter};

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS)]
#[ts(export)]
pub struct InstallConfig {
    #[serde(flatten)]
    pub package: LibraryPackage,

    pub archive_exe_path: Option<PathBuf>,
    pub archive_path_entries: Vec<PathBuf>,
    pub zip_path: String,
}

impl InstallConfig {
    pub async fn new() -> Result<InstallConfig> {
        let mut package = Package::default();
        package.refresh().await?;
        let install_config = InstallConfig {
            package: LibraryPackage {
                package,
                ..Default::default()
            },
            ..Default::default()
        };
        Ok(install_config)
    }
}

pub async fn install(config: InstallConfig, app_handle: &AppHandle) -> Result<()> {
    println!("{config:#?}");
    let mut config = config;
    config.package.package.refresh().await?;
    app_handle.emit("app_install_progress", 0)?;

    let mut package = config.package.package.clone();
    let install_path = &config.package.library_path.join(&package.id);
    let contents_path = &install_path.join("Contents");

    fs::create_dir_all(&contents_path).await?;
    extract_archive_files(
        &config.zip_path,
        contents_path,
        Some(app_handle),
        package.archive_password.as_deref(),
        "install_progress",
    )
    .await?;

    if config.archive_exe_path.is_some() {
        package.exe_path =
            super::flatten_nested_folders(contents_path, config.archive_exe_path).await?;

        if let Some(exe_path) = &package.exe_path {
            let mut shell_link = ShellLink::new(contents_path.join(exe_path))?;
            if package.config.custom_icon {
                if let Some(icon) = &package.info.icon {
                    let icon_path = convert_base64_to_ico(icon, install_path).await?;
                    shell_link.set_icon_location(Some(icon_path));
                }
            }

            if package.config.desktop_shortcut {
                create_desktop_shortcut(&shell_link, &package.info.name)?;
            }

            if package.config.start_menu_shortcut {
                create_start_menu_shortcut(&shell_link, &package.install_scope, &package.info.name)
                    .await?;
            }

            if package.config.registry_key {
                create_registry_entries(&package, contents_path)?;
            }
        }
    } else {
        super::flatten_nested_folders(contents_path, config.archive_exe_path).await?;
    }

    if let Some(entries) = package.config.path_entries {
        let new_entries = if !config.archive_path_entries.is_empty() {
            config
                .archive_path_entries
                .iter()
                .map(|p| contents_path.join(p))
                .collect()
        } else if entries.is_empty() {
            vec![contents_path.clone()]
        } else {
            entries
        };

        package.config.path_entries = Some(new_entries.clone());
        add_to_path(&new_entries, &package.install_scope)?;
    }

    config.package.package = package;

    Library::add(config.package).await?;
    app_handle.emit("install_progress", 101)?;

    Ok(())
}
