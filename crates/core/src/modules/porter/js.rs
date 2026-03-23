pub use inner::JsPorter;

mod get;
mod helpers;
mod runtime;
#[cfg(test)]
mod sdk;

mod inner {
    use std::collections::HashMap;

    use async_trait::async_trait;
    use serde_json::{Value, Value as JsonValue};
    use utils::compile::to_js;

    use crate::{
        entry::{Entries, EntryInput},
        operation::{
            InstallOperation, ModifyOperation, ReintegrateOperation, RepairOperation,
            UninstallOperation, UpdateOperation,
        },
        porter::{Config, Metadata, Porter, js::get},
        prelude::*,
    };

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
    #[serde(rename_all = "snake_case")]
    pub struct JsPorter {
        pub(crate) id: String,
        #[serde(skip)]
        pub(crate) script: String,
        pub(crate) metadata: Metadata,
        pub(crate) entries: Entries,

        #[serde(skip)]
        pub(crate) entry_input: Option<EntryInput>,
        #[serde(skip)]
        pub(crate) select_results: Option<HashMap<String, JsonValue>>,
        #[serde(skip)]
        pub(crate) config_values: Option<HashMap<String, Value>>,
    }

    #[async_trait]
    impl Porter for JsPorter {
        async fn from_id(id: &str) -> Result<Self> {
            let porter_path = std::env::current_exe()
                .context("Failed to get current executable path")?
                .parent()
                .ok_or_else(|| anyhow!("Failed to get parent directory of current executable"))?
                .join("porters")
                .join(format!("{id}.ts"));
            let source = tokio::fs::read_to_string(&porter_path)
                .await
                .with_context(|| {
                    format!("Failed to read porter script: {}", porter_path.display())
                })?;
            let script = to_js(&source).with_context(|| {
                format!(
                    "Failed to compile porter script to JS: {}",
                    porter_path.display()
                )
            })?;

            Ok(Self {
                id: id.to_owned(),
                script: script.clone(),
                metadata: get::metadata(&script).await?,
                entries: get::entries(&script).await?,
                entry_input: None,
                select_results: None,
                config_values: None,
            })
        }

        fn id(&self) -> &str {
            &self.id
        }

        fn script(&self) -> &str {
            &self.script
        }

        fn metadata(&self) -> Metadata {
            self.metadata.clone()
        }

        fn entries(&self) -> Entries {
            self.entries.clone()
        }

        async fn select(&mut self, entry_input: EntryInput) -> Result<HashMap<String, Value>> {
            self.entry_input = Some(entry_input.clone());
            self.select_results = Some(get::select(self, entry_input).await?);
            Ok(self.select_results.clone().unwrap_or_default())
        }

        async fn config(&mut self) -> Result<Config> {
            Ok(get::config(self).await?)
        }

        async fn plan_install(
            &mut self,
            config_values: HashMap<String, Value>,
        ) -> Result<InstallOperation> {
            self.config_values = Some(config_values);
            get::plan_install(self).await
        }

        async fn plan_uninstall(&self, app_id: String) -> Result<UninstallOperation> {
            Ok(UninstallOperation {
                app_id,
                deriving: true,
                tasks: get::plan_operation(&self, "uninstall").await?,
            })
        }

        async fn plan_update(&self, app_id: String) -> Result<UpdateOperation> {
            Ok(UpdateOperation {
                app_id,
                enabled: true,
                deriving: true,
                tasks: get::plan_operation(&self, "update").await?,
            })
        }

        async fn plan_modify(&self, app_id: String) -> Result<ModifyOperation> {
            Ok(ModifyOperation {
                app_id,
                enabled: true,
                deriving: true,
                tasks: get::plan_operation(&self, "modify").await?,
            })
        }

        async fn plan_reintegrate(&self, app_id: String) -> Result<ReintegrateOperation> {
            Ok(ReintegrateOperation {
                app_id,
                enabled: true,
                deriving: true,
                tasks: get::plan_operation(&self, "reintegrate").await?,
            })
        }

        async fn plan_repair(&self, app_id: String) -> Result<RepairOperation> {
            Ok(RepairOperation {
                app_id,
                enabled: true,
                deriving: true,
                tasks: get::plan_operation(&self, "repair").await?,
            })
        }
    }
}
