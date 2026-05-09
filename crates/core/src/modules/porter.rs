pub use database::PorterDatabase;
pub use inner::{CURRENT_PORTER, Config, Metadata, Porter, PorterDto};
pub(crate) use inner::{ConfigValues, SelectResults};

mod database;
mod get;
mod helpers;
mod runtime;
pub mod sdk;

mod inner {
    use std::{
        collections::HashMap,
        fmt::Debug,
        path::{Path, PathBuf},
        sync::{Arc, RwLock},
    };

    use serde_json::Value as JsonValue;
    use tokio::sync::Mutex;
    use utils::compile::to_js;

    use crate::{
        entry::{Entries, EntryInput},
        operation::{
            InstallOperation, ModifyOperation, ReintegrateOperation, RepairOperation,
            UninstallOperation, UpdateOperation,
        },
        porter::get,
        prelude::*,
    };

    #[derive(Debug)]
    pub struct CurrentPorter(RwLock<Option<Arc<Mutex<Porter>>>>);

    pub static CURRENT_PORTER: CurrentPorter = CurrentPorter(RwLock::new(None));

    impl CurrentPorter {
        pub fn set(&self, porter: Option<Porter>) -> Result<()> {
            let mut guard = self
                .0
                .write()
                .map_err(|_| anyhow!("Failed to set current porter"))?;
            *guard = porter.map(|porter| Arc::new(Mutex::new(porter)));
            Ok(())
        }

        pub fn get(&self) -> Option<Arc<Mutex<Porter>>> {
            self.0.read().map_or_else(|_| None, |guard| guard.clone())
        }
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Default)]
    #[serde(rename_all = "snake_case")]
    pub struct Porter {
        pub(crate) identifier: String,
        pub(crate) metadata: Metadata,
        pub(crate) entries: Entries,

        #[serde(skip)]
        pub(crate) script: String,

        #[serde(skip)]
        pub(crate) entry_input: Option<EntryInput>,
        #[serde(skip)]
        pub(crate) select_results: Option<SelectResults>,
        #[serde(skip)]
        pub(crate) config_values: Option<ConfigValues>,
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Default)]
    #[serde(rename_all = "snake_case")]
    pub struct PorterDto {
        pub(crate) identifier: String,
        pub(crate) metadata: Metadata,
        pub(crate) entries: Entries,
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Default)]
    #[serde(rename_all = "snake_case")]
    pub struct Metadata {
        pub(crate) name: String,
        pub(crate) icon: Option<String>,
        pub(crate) version: String,
        pub(crate) author: String,
        pub(crate) description: String,
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Default)]
    #[serde(rename_all = "snake_case")]
    pub struct Config {
        pub(crate) all: Vec<Section>,
        pub(crate) archive: Vec<Section>,
        pub(crate) dir: Vec<Section>,
        pub(crate) executable: Vec<Section>,
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Default)]
    #[serde(rename_all = "snake_case")]
    pub(crate) struct Section {
        pub(crate) name: Option<String>,
        pub(crate) config: Vec<Input>,
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
    #[serde(rename_all = "snake_case")]
    pub(crate) struct Input {
        pub(crate) name: String,
        pub(crate) label: String,
        pub(crate) r#type: InputType,
        pub(crate) default: Option<JsonValue>,
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
    #[serde(rename_all = "snake_case")]
    pub(crate) enum InputType {
        String,
        Number,
        Bool,
        Select(SelectType, Vec<String>),

        ExecutableType,
        Scope,
        Path,
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Copy)]
    #[serde(rename_all = "snake_case")]
    pub(crate) enum SelectType {
        Single,
        Multiple,
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Default)]
    #[serde(rename_all = "snake_case")]
    pub(crate) struct SelectResults(HashMap<String, JsonValue>);

    impl From<HashMap<String, JsonValue>> for SelectResults {
        fn from(value: HashMap<String, JsonValue>) -> Self {
            Self(value)
        }
    }

    impl From<SelectResults> for HashMap<String, JsonValue> {
        fn from(value: SelectResults) -> Self {
            value.0
        }
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
    #[serde(rename_all = "snake_case")]
    pub(crate) struct ConfigValues(HashMap<String, JsonValue>);

    impl From<HashMap<String, JsonValue>> for ConfigValues {
        fn from(value: HashMap<String, JsonValue>) -> Self {
            Self(value)
        }
    }

    impl From<ConfigValues> for HashMap<String, JsonValue> {
        fn from(value: ConfigValues) -> Self {
            value.0
        }
    }

    impl Porter {
        pub async fn from_identifier(identifier: &str) -> Result<Self> {
            let porter_path = Self::resolve_porters_dir()?.join(format!("{identifier}.ts"));
            Self::from_path(&porter_path).await
        }

        pub async fn from_path(path: &Path) -> Result<Self> {
            let source = tokio::fs::read_to_string(path)
                .await
                .with_context(|| format!("Failed to read porter script: {}", path.display()))?;
            let script = to_js(&source).with_context(|| {
                format!("Failed to compile porter script to JS: {}", path.display())
            })?;

            Ok(Self {
                identifier: get::identifier(&script).await?,
                metadata: get::metadata(&script).await?,
                entries: get::entries(&script).await?,
                script: script.clone(),
                entry_input: None,
                select_results: None,
                config_values: None,
            })
        }

        pub(crate) fn resolve_porters_dir() -> Result<PathBuf> {
            let exe_parent = std::env::current_exe()
                .context("Failed to get current executable path")?
                .parent()
                .map(Path::to_path_buf)
                .ok_or_else(|| anyhow!("Failed to get parent directory of current executable"))?;

            let mut candidates = vec![exe_parent.join("porters")];

            if let Ok(cwd) = std::env::current_dir() {
                candidates.push(cwd.join("porters"));
            }

            candidates.push(
                Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("..")
                    .join("..")
                    .join("porters"),
            );

            for path in &candidates {
                if path.exists() {
                    return Ok(path.clone());
                }
            }

            Ok(candidates.remove(0))
        }

        #[must_use]
        pub fn to_dto(&self) -> PorterDto {
            PorterDto {
                identifier: self.identifier(),
                metadata: self.metadata(),
                entries: self.entries(),
            }
        }

        #[must_use]
        pub fn identifier(&self) -> String {
            self.identifier.clone()
        }

        #[must_use]
        pub fn metadata(&self) -> Metadata {
            self.metadata.clone()
        }

        #[must_use]
        pub fn entries(&self) -> Entries {
            self.entries.clone()
        }

        #[must_use]
        pub fn script(&self) -> &str {
            &self.script
        }

        pub async fn select(
            &mut self,
            entry_input: EntryInput,
        ) -> Result<HashMap<String, JsonValue>> {
            self.entry_input = Some(entry_input.clone());
            self.select_results = Some(get::select(self, entry_input).await?.into());
            Ok(self
                .select_results
                .clone()
                .map(Into::into)
                .unwrap_or_default())
        }

        pub async fn config(&mut self) -> Result<Config> {
            get::config(self).await
        }

        pub async fn plan_install(
            &mut self,
            config_values: HashMap<String, JsonValue>,
        ) -> Result<InstallOperation> {
            self.config_values = Some(config_values.into());
            get::plan_install(self).await
        }

        pub async fn plan_uninstall(&self, app_id: String) -> Result<UninstallOperation> {
            Ok(UninstallOperation {
                app_id,
                deriving: true,
                tasks: get::plan_operation(self, "uninstall").await?,
            })
        }

        pub async fn plan_update(&self, app_id: String) -> Result<UpdateOperation> {
            Ok(UpdateOperation {
                app_id,
                enabled: true,
                deriving: true,
                tasks: get::plan_operation(self, "update").await?,
            })
        }

        pub async fn plan_modify(&self, app_id: String) -> Result<ModifyOperation> {
            Ok(ModifyOperation {
                app_id,
                enabled: true,
                deriving: true,
                tasks: get::plan_operation(self, "modify").await?,
            })
        }

        pub async fn plan_reintegrate(&self, app_id: String) -> Result<ReintegrateOperation> {
            Ok(ReintegrateOperation {
                app_id,
                enabled: true,
                deriving: true,
                tasks: get::plan_operation(self, "reintegrate").await?,
            })
        }

        pub async fn plan_repair(&self, app_id: String) -> Result<RepairOperation> {
            Ok(RepairOperation {
                app_id,
                enabled: true,
                deriving: true,
                tasks: get::plan_operation(self, "repair").await?,
            })
        }
    }
}
