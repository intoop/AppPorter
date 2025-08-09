use std::path::Path;

use crate::{
    configs::library::*,
    operations::{extract_archive_files, flatten_nested_folders},
    utils::path::add_to_path,
};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};
use ts_rs::TS;

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, TS)]
#[ts(export)]
pub struct ToolInstallConfig {
    pub tool: Tool,
    pub archive_path_dir: Option<String>,
    pub zip_path: String,
}

pub async fn install_tool(config: ToolInstallConfig, app: &AppHandle) -> Result<String> {
    let mut config = config;
    Library::init_tool(&mut config.tool).await?;

    app.emit("tool_install_progress", 0)?;

    tokio::fs::create_dir_all(&config.tool.details.path.install_path).await?;
    extract_archive_files(
        &config.zip_path,
        &config.tool.details.path.install_path,
        Some(app),
        config.tool.archive_password.as_deref(),
        "tool_install_progress",
    )
    .await?;

    flatten_nested_folders(&config.tool.details.path.install_path, None).await?;

    if let Some(path) = &config.tool.details.config.add_to_path {
        let path_to_add = if let Some(archive_path_dir) = &config.archive_path_dir {
            let normalized_path = archive_path_dir
                .trim_start_matches(['/', '\\'])
                .replace("/", "\\");
            format!(
                "{}\\{}",
                config.tool.details.path.install_path, normalized_path
            )
        } else if path.is_empty() {
            Path::new(&config.tool.details.path.install_path)
                .parent()
                .expect("Failed to get parent directory")
                .to_string_lossy()
                .to_string()
        } else {
            path.clone()
        };

        config.tool.details.config.add_to_path = Some(path_to_add.clone());
        add_to_path(&path_to_add, true)?;
    }

    let mut app_list = Library::load().await?;
    app_list.add_tool(config.tool.clone()).await?;

    app.emit("tool_install_progress", 101)?;

    Ok(config.tool.details.path.install_path)
}
