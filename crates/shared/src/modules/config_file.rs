use serde::{Serialize, de::DeserializeOwned};
use std::{path::PathBuf, result::Result};

pub trait ConfigFile: DeserializeOwned + Serialize + Default {
    type Error: From<std::io::Error> + From<serde_json::Error>;

    fn get_file_path() -> Result<PathBuf, Self::Error>;

    #[tracing::instrument(skip_all)]
    fn create_default() -> Result<Self, Self::Error> {
        let default_config = Self::default();
        let config_path = Self::get_file_path()?;

        if let Some(parent) = config_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        std::fs::write(&config_path, serde_json::to_string_pretty(&default_config)?)?;
        Ok(default_config)
    }

    #[tracing::instrument(skip_all)]
    fn try_read() -> Result<Self, Self::Error> {
        let config_path = Self::get_file_path()?;

        if !config_path.try_exists()? {
            return Self::create_default();
        }

        let content = std::fs::read_to_string(&config_path)?;
        Ok(serde_json::from_str(&content)?)
    }

    #[tracing::instrument(skip_all)]
    fn read() -> Result<Self, Self::Error> {
        match Self::try_read() {
            Ok(config) => Ok(config),
            Err(_) => Self::create_default(),
        }
    }

    #[tracing::instrument(skip_all)]
    fn save(&self) -> Result<(), Self::Error> {
        let config_path = Self::get_file_path()?;
        std::fs::write(&config_path, serde_json::to_string_pretty(self)?)?;
        Ok(())
    }
}
