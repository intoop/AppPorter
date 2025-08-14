use super::{AppValidationStatus, Library, ToolValidationStatus};
use crate::configs::library::{App, Tool};
use anyhow::Result;
use sqlx::Row;
use uuid::Uuid;

impl Library {
    pub async fn init_app(config: &mut App) -> Result<()> {
        if config.id.is_empty() {
            config.id = Uuid::new_v4().to_string();
        }
        if config.timestamp_add.is_empty() {
            config.timestamp_add = chrono::Utc::now().to_rfc3339();
        }
        config.timestamp_update = chrono::Utc::now().to_rfc3339();
        Ok(())
    }

    pub async fn init_tool(config: &mut Tool) -> Result<()> {
        if config.id.is_empty() {
            config.id = Uuid::new_v4().to_string();
        }
        if config.timestamp_add.is_empty() {
            config.timestamp_add = chrono::Utc::now().to_rfc3339();
        }
        config.timestamp_update = chrono::Utc::now().to_rfc3339();
        Ok(())
    }

    pub async fn add_app(&mut self, config: App) -> Result<()> {
        let mut config = config;
        Library::init_app(&mut config).await?;

        config.installed = true;
        config.validation_status = AppValidationStatus {
            file_exists: true,
            registry_valid: true,
            path_exists: true,
        };

        let pool = Self::get_pool().await?;

        sqlx::query(
            r#"
            INSERT OR REPLACE INTO apps (
                id, timestamp_add, timestamp_update, installed, url, archive_password,
                current_user_only, name, icon, publisher, version,
                custom_icon, create_desktop_shortcut, create_start_menu_shortcut,
                create_registry_key, add_to_path, install_path, full_path,
                file_exists, registry_valid, path_exists,
                update_available, last_final_url, last_etag, last_modify, last_check
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
        )
        .bind(&config.id)
        .bind(&config.timestamp_add)
        .bind(&config.timestamp_update)
        .bind(config.installed)
        .bind(&config.url)
        .bind(&config.archive_password)
        .bind(config.details.current_user_only)
        .bind(&config.details.info.name)
        .bind(&config.details.info.icon)
        .bind(&config.details.info.publisher)
        .bind(&config.details.info.version)
        .bind(config.details.config.custom_icon)
        .bind(config.details.config.create_desktop_shortcut)
        .bind(config.details.config.create_start_menu_shortcut)
        .bind(config.details.config.create_registry_key)
        .bind(&config.details.config.add_to_path)
        .bind(&config.details.path.install_path)
        .bind(&config.details.path.full_path)
        .bind(config.validation_status.file_exists)
        .bind(config.validation_status.registry_valid)
        .bind(config.validation_status.path_exists)
        .bind(config.update_status.update_available)
        .bind(&config.update_status.last_final_url)
        .bind(&config.update_status.last_etag)
        .bind(&config.update_status.last_modify)
        .bind(&config.update_status.last_check)
        .execute(pool)
        .await?;

        if let Some(existing_app) = self.apps.iter_mut().find(|app| app.id == config.id) {
            *existing_app = config;
        } else {
            self.apps.push(config);
        }

        Ok(())
    }

    pub async fn add_tool(&mut self, config: Tool) -> Result<()> {
        let mut config = config;
        Library::init_tool(&mut config).await?;

        config.installed = true;
        config.validation_status = ToolValidationStatus {
            file_exists: true,
            path_exists: true,
        };

        let pool = Self::get_pool().await?;

        sqlx::query(
            r#"
            INSERT OR REPLACE INTO tools (
                id, timestamp_add, timestamp_update, installed, url, archive_password,
                name, add_to_path, install_path,
                file_exists, path_exists,
                update_available, last_final_url, last_etag, last_modify, last_check
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
        )
        .bind(&config.id)
        .bind(&config.timestamp_add)
        .bind(&config.timestamp_update)
        .bind(config.installed)
        .bind(&config.url)
        .bind(&config.archive_password)
        .bind(&config.details.info.name)
        .bind(&config.details.config.add_to_path)
        .bind(&config.details.path.install_path)
        .bind(config.validation_status.file_exists)
        .bind(config.validation_status.path_exists)
        .bind(config.update_status.update_available)
        .bind(&config.update_status.last_final_url)
        .bind(&config.update_status.last_etag)
        .bind(&config.update_status.last_modify)
        .bind(&config.update_status.last_check)
        .execute(pool)
        .await?;

        if let Some(existing_tool) = self.tools.iter_mut().find(|tool| tool.id == config.id) {
            *existing_tool = config;
        } else {
            self.tools.push(config);
        }

        Ok(())
    }

    pub async fn uninstall_app(&mut self, id: &str) -> Result<()> {
        let pool = Self::get_pool().await?;

        let row = sqlx::query("SELECT url FROM apps WHERE id = ?")
            .bind(id)
            .fetch_optional(pool)
            .await?;

        if let Some(row) = row {
            let url: String = row.get("url");
            if !url.is_empty() {
                sqlx::query("UPDATE apps SET installed = ? WHERE id = ?")
                    .bind(false)
                    .bind(id)
                    .execute(pool)
                    .await?;

                if let Some(app) = self.apps.iter_mut().find(|app| app.id == id) {
                    app.installed = false;
                }
            } else {
                sqlx::query("DELETE FROM apps WHERE id = ?")
                    .bind(id)
                    .execute(pool)
                    .await?;

                self.apps.retain(|app| app.id != id);
            }
        }
        Ok(())
    }

    pub async fn uninstall_tool(&mut self, id: &str) -> Result<()> {
        let pool = Self::get_pool().await?;

        let row = sqlx::query("SELECT url FROM tools WHERE id = ?")
            .bind(id)
            .fetch_optional(pool)
            .await?;

        if let Some(row) = row {
            let url: String = row.get("url");
            if !url.is_empty() {
                sqlx::query("UPDATE tools SET installed = ? WHERE id = ?")
                    .bind(false)
                    .bind(id)
                    .execute(pool)
                    .await?;

                if let Some(tool) = self.tools.iter_mut().find(|tool| tool.id == id) {
                    tool.installed = false;
                }
            } else {
                sqlx::query("DELETE FROM tools WHERE id = ?")
                    .bind(id)
                    .execute(pool)
                    .await?;

                self.tools.retain(|tool| tool.id != id);
            }
        }
        Ok(())
    }

    pub async fn remove(&mut self, id: &str) -> Result<()> {
        let pool = Self::get_pool().await?;

        sqlx::query("DELETE FROM apps WHERE id = ?")
            .bind(id)
            .execute(pool)
            .await?;

        sqlx::query("DELETE FROM tools WHERE id = ?")
            .bind(id)
            .execute(pool)
            .await?;

        self.apps.retain(|app| app.id != id);
        self.tools.retain(|tool| tool.id != id);
        Ok(())
    }
}
