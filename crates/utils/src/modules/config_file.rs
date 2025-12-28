use serde::de::DeserializeOwned;

use crate::prelude::*;

#[derive(Debug, Error)]
pub enum ConfigFileError {
    #[error("Failed to ensure config directory {path}")]
    CreateDir {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to write config file {path}")]
    Write {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to read config file {path}")]
    Read {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to read config text {path}")]
    ReadText {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to serialize config")]
    Serialize(#[source] serde_json::Error),
    #[error("Failed to deserialize config {path}")]
    Deserialize {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error("Failed to check config existence {path}")]
    Exists {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

pub type ConfigFileResult<T> = Result<T, ConfigFileError>;

#[async_trait::async_trait]
pub trait ConfigFile: DeserializeOwned + Serialize + Default + Clone + Send + 'static {
    fn get_file_path() -> ConfigFileResult<PathBuf>;

    async fn create_default() -> ConfigFileResult<Self> {
        let default_config = Self::default();
        let config_path = Self::get_file_path()?;

        if let Some(parent) = config_path.parent() {
            tokio::fs::create_dir_all(parent).await.map_err(|source| {
                ConfigFileError::CreateDir {
                    path: parent.to_path_buf(),
                    source,
                }
            })?;
        }

        tokio::fs::write(
            &config_path,
            serde_json::to_string_pretty(&default_config).map_err(ConfigFileError::Serialize)?,
        )
        .await
        .map_err(|source| ConfigFileError::Write {
            path: config_path.clone(),
            source,
        })?;
        Ok(default_config)
    }

    async fn read() -> ConfigFileResult<Self> {
        let config_path = Self::get_file_path()?;

        if !tokio::fs::try_exists(&config_path)
            .await
            .map_err(|source| ConfigFileError::Exists {
                path: config_path.clone(),
                source,
            })?
        {
            return Self::create_default().await;
        }

        let content = tokio::fs::read_to_string(&config_path)
            .await
            .map_err(|source| ConfigFileError::ReadText {
                path: config_path.clone(),
                source,
            })?;
        Ok(
            serde_json::from_str(&content).map_err(|source| ConfigFileError::Deserialize {
                path: config_path.clone(),
                source,
            })?,
        )
    }

    async fn save(&self) -> ConfigFileResult<()> {
        let config_path = Self::get_file_path()?;
        tokio::fs::write(
            &config_path,
            serde_json::to_string_pretty(self).map_err(ConfigFileError::Serialize)?,
        )
        .await
        .map_err(|source| ConfigFileError::Write {
            path: config_path,
            source,
        })?;
        Ok(())
    }
}
