use super::utils::*;
use crate::{app::utils::InstallSource, core::utils::extract_archive_files, prelude::*};
use futures_util::future::BoxFuture;
use mslnk::ShellLink;
use tauri::{AppHandle, Emitter};

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, Type)]
pub(crate) struct InstallConfig {
    #[serde(flatten)]
    pub(crate) lib_app: LibraryApp,
    pub(crate) source: InstallSource,
}

impl InstallConfig {
    pub(crate) async fn new() -> Result<InstallConfig> {
        Ok(InstallConfig {
            lib_app: LibraryApp::new().await?,
            ..Default::default()
        })
    }
}

#[command(async)]
#[specta]
pub(crate) async fn install(config: InstallConfig, app_handle: AppHandle) -> Result<LibraryApp> {
    println!("Starting installation process");
    println!("App ID: {}", config.lib_app.app.id);
    println!("App name: {}", config.lib_app.app.info.name);
    println!("Install path: {:?}", config.lib_app.install_path);
    println!("Contents path: {:?}", config.lib_app.contents_path);

    let mut config = config;
    config.lib_app.refresh().await?;
    println!("Library app refreshed successfully");

    app_handle.emit("app_install_progress", 0)?;
    println!("Emitted install progress: 0%");

    fs::create_dir_all(&config.lib_app.contents_path).await?;
    println!(
        "Created contents directory: {:?}",
        config.lib_app.contents_path
    );

    match config.source {
        InstallSource::Executable(ref path) => {
            println!("Installing from executable: {:?}", path);
            let file_name = path
                .file_name()
                .ok_or_else(|| anyhow::anyhow!("Invalid executable path"))?;
            let target_path = config.lib_app.contents_path.join(file_name);
            println!("Copying executable to: {:?}", target_path);
            fs::copy(path, &target_path).await?;
            println!("Executable copied successfully");
        }
        InstallSource::Archive(ref source_config) => {
            println!("Installing from archive: {:?}", source_config.path);
            println!(
                "Archive password provided: {}",
                config.lib_app.app.archive_password.is_some()
            );
            extract_archive_files(
                source_config.path.to_string_lossy().as_ref(),
                &config.lib_app.contents_path,
                Some(&app_handle),
                config.lib_app.app.archive_password.as_deref(),
                "install_progress",
            )
            .await?;
            println!("Archive extracted successfully");
        }
        InstallSource::Folder(ref source_config) => {
            println!("Installing from folder: {:?}", source_config.path);
            let source_path = PathBuf::from(&source_config.path);
            let mut entries = fs::read_dir(&source_path).await?;
            let mut file_count = 0;

            while let Some(entry) = entries.next_entry().await? {
                let source = entry.path();
                let target = config.lib_app.contents_path.join(entry.file_name());

                if source.is_dir() {
                    println!("Copying directory: {:?} -> {:?}", source, target);
                    copy_dir_recursive(source.to_path_buf(), target.to_path_buf()).await?;
                } else {
                    println!("Copying file: {:?} -> {:?}", source, target);
                    fs::copy(&source, &target).await?;
                }
                file_count += 1;
            }
            println!(
                "Folder copied successfully, {} entries processed",
                file_count
            );
        }
    }
    app_handle.emit("install_progress", 100)?;
    println!("Emitted install progress: 100%");

    match &config.source {
        InstallSource::Folder(source_config) | InstallSource::Archive(source_config) => {
            println!("Processing exe_path from source config");
            if let Some(exe_path) = &source_config.exe_path {
                println!("Exe path specified: {:?}", exe_path);
                config.lib_app.app.exe_path =
                    flatten_nested_folders(&config.lib_app.contents_path, Some(exe_path.clone()))
                        .await?;
                println!(
                    "Nested folders flattened with exe_path: {:?}",
                    config.lib_app.app.exe_path
                );
            } else {
                println!("No exe_path specified, flattening nested folders");
                flatten_nested_folders(&config.lib_app.contents_path, None).await?;
                println!("Nested folders flattened");
            };
        }
        InstallSource::Executable(path) => {
            println!("Setting exe_path from executable source: {:?}", path);
            if let Some(file_name) = path.file_name() {
                config.lib_app.app.exe_path = Some(PathBuf::from(file_name));
                println!("Exe path set to: {:?}", config.lib_app.app.exe_path);
            }
        }
    }

    if let Some(exe_path) = &config.lib_app.app.exe_path {
        println!("Creating shortcuts and registry entries");
        println!("Exe path: {:?}", exe_path);

        let mut shell_link = ShellLink::new(config.lib_app.contents_path.join(exe_path))?;
        println!("Shell link created");

        if config.lib_app.app.config.custom_icon
            && let Some(icon) = &config.lib_app.app.info.icon
        {
            println!("Converting custom icon from base64");
            let icon_path = convert_base64_to_ico(icon, &config.lib_app.install_path).await?;
            shell_link.set_icon_location(Some(icon_path));
            println!("Custom icon set");
        }

        if config.lib_app.app.config.desktop_shortcut {
            println!("Creating desktop shortcut");
            create_desktop_shortcut(&shell_link, &config.lib_app.app.info.name)?;
            println!("Desktop shortcut created");
        }

        if config.lib_app.app.config.start_menu_shortcut {
            println!("Creating start menu shortcut");
            create_start_menu_shortcut(
                &shell_link,
                &config.lib_app.app.install_scope,
                &config.lib_app.app.id,
                &config.lib_app.app.info.name,
            )
            .await?;
            println!("Start menu shortcut created");
        }

        if config.lib_app.app.config.registry_key {
            println!("Creating registry entries");
            create_registry_entries(&config.lib_app.app, &config.lib_app.contents_path)?;
            println!("Registry entries created");
        }
    } else {
        println!("No exe_path found, skipping shortcuts and registry entries");
    }

    match &config.source {
        InstallSource::Folder(source_config) | InstallSource::Archive(source_config) => {
            if let Some(entries) = config.lib_app.app.config.path_entries {
                println!("Processing PATH entries");
                let new_entries = if !source_config.path_entries.is_empty() {
                    println!(
                        "Using {} path entries from source config",
                        source_config.path_entries.len()
                    );
                    source_config
                        .path_entries
                        .iter()
                        .map(|p| config.lib_app.contents_path.join(p))
                        .collect()
                } else if entries.is_empty() {
                    println!("Using default PATH entry: contents path");
                    vec![config.lib_app.contents_path.clone()]
                } else {
                    println!("Using {} existing PATH entries", entries.len());
                    entries
                };

                config.lib_app.app.config.path_entries = Some(new_entries.clone());
                println!("Adding to PATH: {:?}", new_entries);
                add_to_path(&new_entries, &config.lib_app.app.install_scope)?;
                println!("PATH entries added successfully");
            }
        }
        InstallSource::Executable(_) => {
            println!("Adding executable directory to PATH");
            let new_entries = vec![config.lib_app.contents_path.clone()];

            config.lib_app.app.config.path_entries = Some(new_entries.clone());
            println!("Adding to PATH: {:?}", new_entries);
            add_to_path(&new_entries, &config.lib_app.app.install_scope)?;
            println!("PATH entry added successfully");
        }
    }

    config.lib_app.refresh().await?;
    println!("Library app refreshed before adding to library");

    Library::add(config.lib_app.clone()).await?;
    println!("App added to library successfully");

    app_handle.emit("install_progress", 101)?;
    println!("Emitted install progress: 101% (complete)");
    println!("Installation completed successfully");

    Ok(config.lib_app)
}

fn copy_dir_recursive(src: PathBuf, dst: PathBuf) -> BoxFuture<'static, Result<()>> {
    Box::pin(async move {
        println!("Recursive copy: {:?} -> {:?}", src, dst);
        fs::create_dir_all(&dst).await?;
        let mut entries = fs::read_dir(&src).await?;
        let mut entry_count = 0;

        while let Some(entry) = entries.next_entry().await? {
            let source_path = entry.path();
            let target_path = dst.join(entry.file_name());

            if source_path.is_dir() {
                copy_dir_recursive(source_path, target_path).await?;
            } else {
                fs::copy(&source_path, &target_path).await?;
            }
            entry_count += 1;
        }

        println!(
            "Completed recursive copy of {:?}, {} entries processed",
            src, entry_count
        );
        Ok(())
    })
}

#[command(async)]
#[specta]
pub(crate) async fn new_install_config() -> Result<InstallConfig> {
    println!("Creating new install config");
    let config = InstallConfig::new().await?;
    println!("Install config created successfully");
    Ok(config)
}
