#![allow(clippy::needless_pass_by_value)]
#![allow(dead_code)]

use utils::config_file::ConfigFile as _;

use super::define_porter_helpers;
use crate::prelude::*;

define_porter_helpers!(
    pub(crate) mod porter_helpers {
        use super::*;

        #[specta::specta]
        pub(crate) async fn get_preferences()
        -> std::result::Result<crate::preferences::Preferences, String> {
            crate::preferences::Preferences::read()
                .await
                .map_err(|e| e.to_string())
        }

        #[specta::specta]
        pub(crate) async fn get_file_metadata(
            path: String,
        ) -> std::result::Result<utils::windows::file_metadata::ExeDetails, String> {
            utils::windows::file_metadata::get(&path)
                .await
                .map_err(|e| e.to_string())
        }

        #[specta::specta]
        pub(crate) async fn extract_file(
            archive_path: String,
            selected_path: String,
            password: Option<String>,
        ) -> std::result::Result<String, String> {
            let target_path = Path::new("");

            utils::windows::archive::extract_file(
                Path::new(&archive_path),
                &selected_path,
                target_path,
                password.as_deref(),
            )
            .await
            .map_err(|e| e.to_string())?
            .commit()
            .await
            .map_err(|e| e.to_string())?;

            Ok(target_path.to_owned().to_string_lossy().into_owned())
        }

        #[specta::specta]
        pub(crate) fn join_paths(
            path1: String,
            path2: String,
        ) -> std::result::Result<String, String> {
            if path1.is_empty() {
                return Err("path1 cannot be empty".to_owned());
            }

            if path2.is_empty() {
                return Err("path2 cannot be empty".to_owned());
            }

            Ok(Path::new(&path1).join(path2).to_string_lossy().into_owned())
        }

        #[specta::specta]
        pub(crate) fn generate_app_id() -> String {
            Uuid::new_v4().to_string()
        }
    }
);
