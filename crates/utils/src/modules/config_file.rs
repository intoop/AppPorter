use serde::de::DeserializeOwned;

use crate::prelude::*;

#[async_trait]
pub trait ConfigFile: DeserializeOwned + Serialize + Default + Send + 'static {
    fn get_file_path() -> Result<PathBuf>;

    #[tracing::instrument(skip_all, err)]
    async fn create_default() -> Result<Self> {
        let default_config = Self::default();
        let config_path = Self::get_file_path()?;

        if let Some(parent) = config_path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }

        tokio::fs::write(&config_path, serde_json::to_string_pretty(&default_config)?).await?;
        Ok(default_config)
    }

    #[tracing::instrument(skip_all, err)]
    async fn try_read() -> Result<Self> {
        let config_path = Self::get_file_path()?;

        if !tokio::fs::try_exists(&config_path).await? {
            return Self::create_default().await;
        }

        let content = tokio::fs::read_to_string(&config_path).await?;
        Ok(serde_json::from_str(&content)?)
    }

    #[tracing::instrument(skip_all, err)]
    async fn read() -> Result<Self> {
        match Self::try_read().await {
            Ok(config) => Ok(config),
            Err(_) => Self::create_default().await,
        }
    }

    #[tracing::instrument(skip_all, err)]
    async fn save(&self) -> Result<()> {
        let config_path = Self::get_file_path()?;
        tokio::fs::write(&config_path, serde_json::to_string_pretty(self)?).await?;
        Ok(())
    }
}
