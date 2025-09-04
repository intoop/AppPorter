use crate::prelude::*;
use crate::{configs::*, core::*, library::*, operations::*, utils::*};
use Commands::*;
use tauri::AppHandle;

macro_rules! json {
    ($expr:expr) => {
        Ok(serde_json::to_string(&$expr)?)
    };
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(tag = "name")]
pub enum Commands<'a> {
    LoadEnv,
    LoadSettings,
    SaveSettings {
        settings: Settings,
    },
    LoadLibrary,

    NewApp,
    NewInstallConfig,
    HasLink {
        url: &'a str,
    },
    GetApp {
        id: &'a str,
    },
    RefreshInstallConfig {
        config: InstallConfig,
    },

    Cli,
    RegisterContextMenu,
    UnregisterContextMenu,
    Elevate {
        revert: bool,
    },
    Exit {
        code: i32,
    },
    SetStartup,
    RemoveStartup,
    GetAccentColor,

    PreviewUrl {
        url: &'a str,
    },
    Install {
        config: InstallConfig,
    },
    Uninstall {
        id: &'a str,
    },
    Repair {
        id: &'a str,
    },
    Reinstall {
        id: &'a str,
        archive_path: &'a str,
    },
    Modify {
        new_app: LibraryApp,
        id: &'a str,
    },

    OpenApp {
        path: &'a str,
    },
    OpenFolder {
        path: &'a str,
    },
    OpenRegistry {
        app_name: &'a str,
        install_scope: InstallScope,
    },

    GetDetails {
        path: ExePath,
    },
    RunInstaller {
        path: ExePath,
    },
    ConvertIconToBase64 {
        path: &'a str,
    },
    ValidatePath {
        path: &'a str,
    },
    GetArchiveContent {
        path: &'a str,
        password: Option<&'a str>,
    },
    CheckPathEmpty {
        path: &'a str,
    },
    GetTimestamp,
    ValidateFilePath {
        input: &'a str,
    },
    ValidateUrl {
        input: &'a str,
    },
    CheckForUpdates,
    BuildFileTree {
        path: &'a str,
        password: Option<&'a str>,
    },
    ToggleNodeExpansion {
        tree: Vec<FileTreeNode>,
        target_key: &'a str,
    },
    FlattenTree {
        nodes: Vec<FileTreeNode>,
    },
    GetDisks,
}

impl<'a> Commands<'a> {
    async fn execute(self, app_handle: AppHandle) -> Result<String> {
        match self {
            LoadEnv => json!(Env::read().await?),
            LoadSettings => json!(Settings::read().await?),
            SaveSettings { settings } => json!(settings.save().await?),
            LoadLibrary => json!(Library::load().await?),

            NewApp => {
                json!(App::new().await?)
            }
            NewInstallConfig => {
                json!(InstallConfig::new().await?)
            }
            HasLink { url } => json!(Library::load().await?.has_link(url).await),
            GetApp { id } => {
                json!(
                    Library::load()
                        .await?
                        .get_app(id)
                        .await
                        .ok_or(anyhow!("App with ID '{}' not found", id))?
                )
            }
            RefreshInstallConfig { config } => {
                let mut config = config;
                config.refresh().await?;
                json!(config)
            }

            Cli => json!(cli(&app_handle).await?),
            RegisterContextMenu => json!(register_context_menu()?),
            UnregisterContextMenu => json!(unregister_context_menu()?),
            Elevate { revert } => json!(elevate(revert).await?),
            Exit { code } => json!(exit(code).await?),
            SetStartup => json!(set_startup()?),
            RemoveStartup => json!(remove_startup()?),
            GetAccentColor => {
                json!(get_accent_color()?)
            }

            PreviewUrl { url } => json!(preview_url(&app_handle, url).await?),
            Install { config } => {
                json!(install(config, &app_handle).await?)
            }
            Uninstall { id } => json!(uninstall(id).await?),
            Repair { id } => json!(repair(id).await?),
            Reinstall { id, archive_path } => {
                json!(reinstall(id, archive_path).await?)
            }
            Modify { new_app, id } => {
                json!(modify(new_app, id).await?)
            }

            OpenApp { path } => json!(open_app(path).await?),
            OpenFolder { path } => json!(open_folder(path).await?),
            OpenRegistry {
                app_name,
                install_scope,
            } => json!(open_registry(app_name, install_scope).await?),

            GetDetails { path } => json!(get_details(path).await?),
            RunInstaller { path } => json!(
                run_installer(
                    &path.archive_path,
                    &path.executable_path,
                    path.password.as_deref(),
                    &app_handle,
                )
                .await?
            ),
            ConvertIconToBase64 { path } => json!(convert_icon_to_base64(path).await?),
            ValidatePath { path } => json!(validate_path(path).await?),
            GetArchiveContent { path, password } => {
                json!(get_archive_content(path, password).await?)
            }
            CheckPathEmpty { path } => json!(check_path_empty(path).await?),
            GetTimestamp => json!(chrono::Utc::now().to_rfc3339()),
            ValidateFilePath { input } => json!(validate_file_path(input).await?),
            ValidateUrl { input } => json!(validate_url(input).await?),
            CheckForUpdates => {
                json!(check_for_updates().await?)
            }
            BuildFileTree { path, password } => {
                json!(build_file_tree(path, password).await?)
            }
            ToggleNodeExpansion { tree, target_key } => {
                json!(toggle_node_expansion(tree, target_key)?)
            }
            FlattenTree { nodes } => json!(flatten_tree(&nodes)?),
            GetDisks => json!(get_disks().await?),
        }
    }
}

#[tauri::command(async)]
pub async fn exec(cmd: Commands<'_>, app_handle: AppHandle) -> Result<String, String> {
    match cmd.execute(app_handle).await {
        Ok(result) => Ok(result),
        Err(e) => Err(e.to_string()),
    }
}
