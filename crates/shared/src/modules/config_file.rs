use serde::{Serialize, de::DeserializeOwned};
use std::{path::PathBuf, result::Result};

#[async_trait::async_trait]
pub trait ConfigFile: DeserializeOwned + Serialize + Default + Send + 'static {
    type Error: From<std::io::Error> + From<serde_json::Error> + Send;

    fn get_file_path() -> Result<PathBuf, Self::Error>;

    #[tracing::instrument(skip_all)]
    async fn create_default() -> Result<Self, Self::Error> {
        let default_config = Self::default();
        let config_path = Self::get_file_path()?;

        if let Some(parent) = config_path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }

        tokio::fs::write(&config_path, serde_json::to_string_pretty(&default_config)?).await?;
        Ok(default_config)
    }

    #[tracing::instrument(skip_all)]
    async fn try_read() -> Result<Self, Self::Error> {
        let config_path = Self::get_file_path()?;

        if !tokio::fs::try_exists(&config_path).await? {
            return Self::create_default().await;
        }

        let content = tokio::fs::read_to_string(&config_path).await?;
        Ok(serde_json::from_str(&content)?)
    }

    #[tracing::instrument(skip_all)]
    async fn read() -> Result<Self, Self::Error> {
        match Self::try_read().await {
            Ok(config) => Ok(config),
            Err(_) => Self::create_default().await,
        }
    }

    #[tracing::instrument(skip_all)]
    async fn save(&self) -> Result<(), Self::Error> {
        let config_path = Self::get_file_path()?;
        tokio::fs::write(&config_path, serde_json::to_string_pretty(self)?).await?;
        Ok(())
    }
}
