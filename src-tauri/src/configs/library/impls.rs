use super::{App, Library, Tool};
use anyhow::{Result, anyhow};
use once_cell::sync::OnceCell;
use sqlx::SqlitePool;
use std::path::PathBuf;

static DB_POOL: OnceCell<SqlitePool> = OnceCell::new();

impl Library {
    pub fn get_db_path() -> Result<PathBuf> {
        Ok(dirs::config_local_dir()
            .ok_or_else(|| anyhow!("Failed to get local config directory"))?
            .join("PackPorter")
            .join("library.db"))
    }

    pub async fn init_db() -> Result<SqlitePool> {
        let db_path = Self::get_db_path()?;

        if let Some(parent) = db_path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }

        let pool = SqlitePool::connect(&format!("sqlite:{}", db_path.display())).await?;

        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS apps (
                id TEXT PRIMARY KEY,
                timestamp_add TEXT NOT NULL,
                timestamp_update TEXT NOT NULL,
                installed BOOLEAN NOT NULL,
                url TEXT NOT NULL,
                archive_password TEXT,
                current_user_only BOOLEAN NOT NULL,
                name TEXT NOT NULL,
                icon TEXT NOT NULL,
                publisher TEXT NOT NULL,
                version TEXT NOT NULL,
                custom_icon BOOLEAN NOT NULL,
                create_desktop_shortcut BOOLEAN NOT NULL,
                create_start_menu_shortcut BOOLEAN NOT NULL,
                create_registry_key BOOLEAN NOT NULL,
                add_to_path TEXT,
                install_path TEXT NOT NULL,
                full_path TEXT NOT NULL,
                file_exists BOOLEAN NOT NULL,
                registry_valid BOOLEAN NOT NULL,
                path_exists BOOLEAN NOT NULL,
                update_available BOOLEAN NOT NULL,
                last_final_url TEXT NOT NULL,
                last_etag TEXT NOT NULL,
                last_modify TEXT NOT NULL,
                last_check TEXT NOT NULL
            )
        "#,
        )
        .execute(&pool)
        .await?;

        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS tools (
                id TEXT PRIMARY KEY,
                timestamp_add TEXT NOT NULL,
                timestamp_update TEXT NOT NULL,
                installed BOOLEAN NOT NULL,
                url TEXT NOT NULL,
                archive_password TEXT,
                name TEXT NOT NULL,
                add_to_path TEXT,
                install_path TEXT NOT NULL,
                file_exists BOOLEAN NOT NULL,
                path_exists BOOLEAN NOT NULL,
                update_available BOOLEAN NOT NULL,
                last_final_url TEXT NOT NULL,
                last_etag TEXT NOT NULL,
                last_modify TEXT NOT NULL,
                last_check TEXT NOT NULL
            )
        "#,
        )
        .execute(&pool)
        .await?;

        Ok(pool)
    }

    pub async fn get_pool() -> Result<&'static SqlitePool> {
        if let Some(pool) = DB_POOL.get() {
            Ok(pool)
        } else {
            let pool = Self::init_db().await?;
            DB_POOL
                .set(pool)
                .map_err(|_| anyhow!("Failed to set database pool"))?;
            Ok(DB_POOL.get().unwrap())
        }
    }

    pub async fn load() -> Result<Library> {
        let pool = Self::get_pool().await?;

        let apps = sqlx::query_as::<_, App>(
            r#"
            SELECT 
                id, timestamp_add, timestamp_update, installed, url, archive_password,
                current_user_only, name, icon, publisher, version,
                custom_icon, create_desktop_shortcut, create_start_menu_shortcut, 
                create_registry_key, add_to_path, install_path, full_path,
                file_exists, registry_valid, path_exists,
                update_available, last_final_url, last_etag, last_modify, last_check
            FROM apps
        "#,
        )
        .fetch_all(pool)
        .await?;

        let tools = sqlx::query_as::<_, Tool>(
            r#"
            SELECT 
                id, timestamp_add, timestamp_update, installed, url, archive_password,
                name, add_to_path, install_path,
                file_exists, path_exists,
                update_available, last_final_url, last_etag, last_modify, last_check
            FROM tools
        "#,
        )
        .fetch_all(pool)
        .await?;

        let mut library = Library { apps, tools };
        library.validate_installs().await?;
        Ok(library)
    }

    pub async fn has_link(&self, url: &str) -> bool {
        self.apps.iter().any(|app| app.url == url) || self.tools.iter().any(|tool| tool.url == url)
    }

    pub async fn get_app(&self, id: &str) -> Option<App> {
        if let Some(app) = self.apps.iter().find(|app| app.installed && app.id == id) {
            return Some(app.clone());
        }
        None
    }

    pub async fn get_tool(&self, id: &str) -> Option<Tool> {
        if let Some(tool) = self
            .tools
            .iter()
            .find(|tool| tool.installed && tool.id == id)
        {
            return Some(tool.clone());
        }
        None
    }
}
