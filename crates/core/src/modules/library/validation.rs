use windows_registry::CURRENT_USER;

use crate::{library::AppValidationStatus, prelude::*};

impl Library {
    pub async fn validate_installs(&mut self) -> Result<()> {
        for app in &mut **self {
            let file_entries_exist = validate_file_entries(&app.file_entries).await;
            let registry_entries_exist = validate_registry_entries(&app.registry_entries);
            let path_entries_exist = validate_path_entries(&app.path_entries);
            let shortcut_entries_exist = validate_shortcut_entries(&app.shortcut_entries).await;

            app.validation_status = AppValidationStatus {
                file_entries_exist,
                registry_entries_exist,
                path_entries_exist,
                shortcut_entries_exist,
            };

            if !app.library_path.is_empty() {
                let manifest_path = app.library_path[0].join(&app.id).join("manifest.json");
                tokio::fs::write(
                    &manifest_path,
                    serde_json::to_string_pretty(app)
                        .context("Failed to serialize manifest to JSON")?,
                )
                .await
                .with_context(|| {
                    format!("Failed to write manifest file {}", manifest_path.display())
                })?;
            }
        }
        Ok(())
    }
}

async fn validate_file_entries(entries: &[(PathBuf, String)]) -> bool {
    for (path, _checksum) in entries {
        if !tokio::fs::try_exists(path).await.unwrap_or(false) {
            return false;
        }

        #[allow(unreachable_code)]
        {
            let _computed_checksum: String = todo!();
        }
    }
    true
}

fn validate_registry_entries(entries: &[String]) -> bool {
    for entry in entries {
        if let Ok(key) = CURRENT_USER.open(entry) {
            if key.get_value("").is_err() {
                return false;
            }
        } else {
            return false;
        }
    }
    true
}

fn validate_path_entries(entries: &[PathBuf]) -> bool {
    if entries.is_empty() {
        return true;
    }

    #[allow(unreachable_code)]
    {
        let _shim_path: PathBuf = todo!();
        true
    }
}

async fn validate_shortcut_entries(entries: &[PathBuf]) -> bool {
    for entry in entries {
        if !tokio::fs::try_exists(entry).await.unwrap_or(false) {
            return false;
        }
    }
    true
}
