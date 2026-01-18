mod app;
pub mod validation;

pub use app::*;
use appporter_utils::config_file::ConfigFile;

use crate::prelude::*;

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, Type)]
#[serde(default)]
pub struct Libraries(pub Vec<PathBuf>);

impl Libraries {
    pub fn add(&mut self, library_path: PathBuf) {
        self.push(library_path);
    }

    pub fn remove(&mut self, library_path: &PathBuf) {
        self.retain(|path| path != library_path);
    }
}

impl std::ops::Deref for Libraries {
    type Target = Vec<PathBuf>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for Libraries {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

#[async_trait::async_trait]
impl ConfigFile for Libraries {
    fn get_file_path() -> Result<PathBuf> {
        Ok(std::env::current_exe()?
            .parent()
            .ok_or(anyhow!(
                "Failed to get parent directory of current executable"
            ))?
            .join("libraries.json"))
    }
}
