use crate::{
    configs::{
        updates::{init_package, remove},
        *,
    },
    core::*,
    operations::*,
    utils::*,
};
use Commands::*;
use anyhow::{Result, anyhow};
use serde::{Deserialize, Serialize};
use tauri::AppHandle;
use ts_rs::TS;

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

    InitPackage {
        config: LibraryPackage,
    },
    Remove {
        id: &'a str,
    },
    HasLink {
        url: &'a str,
    },
    GetPackage {
        id: &'a str,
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
    InstallPackage {
        config: InstallConfig,
    },
    UninstallApp {
        id: String,
    },
    UninstallTool {
        id: String,
    },
    RepairApp {
        id: String,
    },
    RepairTool {
        id: String,
    },
    ReinstallApp {
        id: String,
        zip_path: &'a str,
    },
    ReinstallTool {
        id: String,
        zip_path: &'a str,
    },
    ModifyApp {
        new_app: LibraryPackage,
        id: String,
    },
    ModifyTool {
        new_tool: Tool,
        id: String,
    },

    OpenApp {
        path: &'a str,
    },
    OpenFolder {
        path: &'a str,
    },
    OpenRegistry {
        app_name: &'a str,
        current_user_only: bool,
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
}

impl<'a> Commands<'a> {
    async fn execute(self, app: AppHandle) -> Result<String> {
        match self {
            LoadEnv => json!(Env::read().await?),
            LoadSettings => json!(Settings::read().await?),
            SaveSettings { settings } => json!(settings.save().await?),
            LoadLibrary => json!(Library::load().await?),

            InitPackage { mut config } => {
                json!(init_package(&mut config).await?)
            }
            Remove { id } => {
                json!(remove(id).await?)
            }
            HasLink { url } => json!(Library::load().await?.has_link(url).await),
            GetPackage { id } => {
                json!(
                    Library::load()
                        .await?
                        .get_package(id)
                        .await
                        .ok_or(anyhow!("App with ID '{}' not found", id))?
                )
            }

            Cli => json!(cli(&app).await?),
            RegisterContextMenu => json!(register_context_menu()?),
            UnregisterContextMenu => json!(unregister_context_menu()?),
            Elevate { revert } => json!(elevate(revert).await?),
            Exit { code } => json!(exit(code).await?),
            SetStartup => json!(set_startup()?),
            RemoveStartup => json!(remove_startup()?),
            GetAccentColor => {
                json!(get_accent_color()?)
            }

            PreviewUrl { url } => json!(preview_url(&app, url).await?),
            InstallPackage { config } => {
                json!(install_package(config, &app).await?)
            }
            UninstallApp { id } => json!(uninstall_app(&id).await?),
            UninstallTool { id } => json!(uninstall_tool(&id).await?),
            RepairApp { id } => json!(repair_app(&id).await?),
            RepairTool { id } => json!(repair_tool(&id).await?),
            ReinstallApp { id, zip_path } => {
                json!(reinstall_app(&id, zip_path).await?)
            }
            ReinstallTool { id, zip_path } => {
                json!(reinstall_tool(&id, zip_path).await?)
            }
            ModifyApp { new_app, id } => {
                json!(modify_app(new_app, &id).await?)
            }
            ModifyTool { new_tool, id } => {
                json!(modify_tool(new_tool, &id).await?)
            }

            OpenApp { path } => json!(open_app(path).await?),
            OpenFolder { path } => json!(open_folder(path).await?),
            OpenRegistry {
                app_name,
                current_user_only,
            } => json!(open_registry(app_name, current_user_only).await?),

            GetDetails { path } => json!(get_details(path).await?),
            RunInstaller { path } => json!(
                run_installer(
                    &path.zip_path,
                    &path.executable_path,
                    path.password.as_deref(),
                    &app,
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
        }
    }
}

#[tauri::command(async)]
pub async fn exec(cmd: Commands<'_>, app: AppHandle) -> Result<String, String> {
    match cmd.execute(app).await {
        Ok(result) => Ok(result),
        Err(e) => Err(e.to_string()),
    }
}
