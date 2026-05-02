use crate::{
    library::{app::AppValidationStatus, database::AppDatabase},
    prelude::*,
    transaction::tasks::{CategoryList, Forward},
};

impl AppDatabase {
    pub async fn validate_installs(&self) -> Result<()> {
        let mut apps = self.get_all_apps().await?;

        for app in &mut apps {
            let file_entries_exist = validate_file_tasks(&app.forward_tasks);
            let registry_entries_exist = validate_registry_tasks(&app.forward_tasks);
            let path_entries_exist = validate_path_tasks(&app.forward_tasks);
            let shortcut_entries_exist = validate_shortcut_tasks(&app.forward_tasks);

            app.validation_status = AppValidationStatus {
                file_entries_exist,
                registry_entries_exist,
                path_entries_exist,
                shortcut_entries_exist,
            };

            if !app.library_path.to_string_lossy().is_empty() {
                let manifest_path = app.library_path.join(&app.id).join("manifest.json");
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

        self.index_apps().await?;

        Ok(())
    }
}

fn validate_file_tasks(tasks: &[CategoryList<Forward>]) -> bool {
    for task in tasks {
        if let CategoryList::File(_) = task {}
    }
    true
}

fn validate_registry_tasks(tasks: &[CategoryList<Forward>]) -> bool {
    for task in tasks {
        if let CategoryList::Registry(_) = task {}
    }
    true
}

fn validate_path_tasks(tasks: &[CategoryList<Forward>]) -> bool {
    for task in tasks {
        if let CategoryList::PathShim(_) = task {}
    }
    true
}

fn validate_shortcut_tasks(tasks: &[CategoryList<Forward>]) -> bool {
    for task in tasks {
        if let CategoryList::Shortcut(_) = task {}
    }
    true
}
