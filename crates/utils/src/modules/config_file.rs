use serde::de::DeserializeOwned;

use crate::prelude::*;

#[async_trait]
pub trait ConfigFile: DeserializeOwned + Serialize + Default + Send + 'static {
    fn get_file_path() -> Result<PathBuf>;

    async fn create_default() -> Result<Self> {
        let default_config = Self::default();
        let config_path = Self::get_file_path()?;

        if let Some(parent) = config_path.parent() {
            tokio::fs::create_dir_all(parent).await.with_context(|| {
                format!("Failed to ensure config directory {}", parent.display())
            })?;
        }

        tokio::fs::write(
            &config_path,
            serde_json::to_string_pretty(&default_config).context("Failed to serialize config")?,
        )
        .await
        .with_context(|| format!("Failed to write config file {}", config_path.display()))?;
        Ok(default_config)
    }

    async fn try_read() -> Result<Self> {
        let config_path = Self::get_file_path()?;

        if !tokio::fs::try_exists(&config_path).await.with_context(|| {
            format!("Failed to check config existence {}", config_path.display())
        })? {
            return Self::create_default().await;
        }

        let content = tokio::fs::read_to_string(&config_path)
            .await
            .with_context(|| format!("Failed to read config text {}", config_path.display()))?;
        Ok(serde_json::from_str(&content)
            .with_context(|| format!("Failed to deserialize config {}", config_path.display()))?)
    }

    async fn read() -> Result<Self> {
        match Self::try_read().await {
            Ok(config) => Ok(config),
            Err(_) => Self::create_default().await,
        }
    }

    async fn save(&self) -> Result<()> {
        let config_path = Self::get_file_path()?;
        tokio::fs::write(
            &config_path,
            serde_json::to_string_pretty(self).context("Failed to serialize config")?,
        )
        .await
        .with_context(|| format!("Failed to write config file {}", config_path.display()))?;
        Ok(())
    }
}
