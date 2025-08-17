use super::{AppValidationStatus, ToolValidationStatus};
use crate::configs::{LibraryPackage, Package};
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

pub async fn add_package(config: LibraryPackage) -> Result<()> {
    let mut config = config;
    init_package(&mut config).await?;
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
