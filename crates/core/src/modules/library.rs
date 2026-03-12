pub(crate) use app::{App, NewApp};
pub use database::AppDatabase;
pub(crate) use inner::Libraries;

mod app;
mod database;
mod validation;

mod inner {
    use utils::config_file::ConfigFile;

    use crate::prelude::*;

    #[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, Type)]
    #[serde(default)]
    pub(crate) struct Library {
        pub(crate) path: PathBuf,
        pub(crate) is_primary: bool,
    }

    #[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, Type)]
    #[serde(default)]
    pub(crate) struct Libraries(pub(crate) Vec<Library>);
    impl Libraries {
        pub(crate) fn add(&mut self, library_path: PathBuf) {
            self.push({
                Library {
                    path: library_path,
                    is_primary: false,
                }
            });
        }

        pub(crate) fn remove(&mut self, library_path: &PathBuf) {
            self.retain(|library| &library.path != library_path);
        }
    }

    impl std::ops::Deref for Libraries {
        type Target = Vec<Library>;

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
}
