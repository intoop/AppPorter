use super::{AppValidationStatus, Library, ToolValidationStatus};
use crate::configs::library::{App, Tool};
use crate::configs::{ConfigFile, LibraryPackage, Package};
use anyhow::Result;
use tokio::fs;
use uuid::Uuid;

pub async fn init_package(config: &mut LibraryPackage) -> Result<()> {
    match config.package.clone() {
        Package::App(mut app) => {
            if app.id.is_empty() {
                app.id = Uuid::new_v4().to_string();
            }
            if app.timestamp_add.is_empty() {
                app.timestamp_add = chrono::Utc::now().to_rfc3339();
            }
            app.timestamp_update = chrono::Utc::now().to_rfc3339();
        }
        Package::Tool(mut tool) => {
            if tool.id.is_empty() {
                tool.id = Uuid::new_v4().to_string();
            }
            if tool.timestamp_add.is_empty() {
                tool.timestamp_add = chrono::Utc::now().to_rfc3339();
            }
            tool.timestamp_update = chrono::Utc::now().to_rfc3339();
        }
    }
    Ok(())
}

pub async fn add_package(config: &mut LibraryPackage) -> Result<()> {
    init_package(config).await?;
    match config.package.clone() {
        Package::App(mut app) => {
            app.validation_status = AppValidationStatus {
                exe_exists: true,
                desktop_shortcut_exists: true,
                start_menu_shortcut_exists: true,
                registry_valid: true,
                path_exists: true,
            };

            fs::write(
                config.library_path.join(&app.id).join("manifest.json"),
                serde_json::to_string_pretty(&app)?,
            )
            .await?;
        }
        Package::Tool(mut tool) => {
            tool.validation_status = ToolValidationStatus {
                files_exists: true,
                path_exists: true,
            };

            fs::write(
                config.library_path.join(&tool.id).join("manifest.json"),
                serde_json::to_string_pretty(&tool)?,
            )
            .await?;
        }
    }
    Ok(())
}

pub async fn uninstall_app(&mut self, id: &str) -> Result<()> {
    let app_index = self
        .apps
        .iter()
        .position(|existing_app| existing_app.id == id);
    if let Some(index) = app_index {
        if !self.apps[index].url.is_empty() {
            self.apps[index].installed = false;
        } else {
            self.apps.remove(index);
        }
    }
    self.save().await?;
    Ok(())
}
pub async fn uninstall_tool(&mut self, id: &str) -> Result<()> {
    let tool_index = self
        .tools
        .iter()
        .position(|existing_tool| existing_tool.id == id);
    if let Some(index) = tool_index {
        if !self.tools[index].url.is_empty() {
            self.tools[index].installed = false;
        } else {
            self.tools.remove(index);
        }
    }
    self.save().await?;
    Ok(())
}
pub async fn remove(&mut self, id: &str) -> Result<()> {
    self.apps.retain(|app| app.id != id);
    self.tools.retain(|tool| tool.id != id);
    self.save().await?;
    Ok(())
}
