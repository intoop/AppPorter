pub use database::PorterDatabase;
pub(crate) use inner::{Config, Porter};
pub use inner::{Metadata, PORTER};
pub(crate) use js::JsPorter;
pub use js::get;

mod database;
mod js;

mod inner {
    use std::{
        collections::HashMap,
        sync::{Arc, OnceLock, RwLock},
    };

    use anyhow::Ok;
    use async_trait::async_trait;
    use serde_json::Value;

    use crate::{
        moderator::EntryInput,
        operation::{
            InstallOperation, ModifyOperation, ReintegrateOperation, RepairOperation,
            UninstallOperation, UpdateOperation,
        },
        prelude::*,
    };

    pub struct CurrentPorter(OnceLock<RwLock<Option<Arc<dyn Porter + Send + Sync>>>>);

    pub static PORTER: CurrentPorter = CurrentPorter(OnceLock::new());

    impl CurrentPorter {
        pub fn set(&self, porter: Option<Box<dyn Porter + Send + Sync>>) -> Result<()> {
            self.0
                .set(RwLock::new(porter.map(Arc::from)))
                .map_err(|_| anyhow!("Failed to set progress sender"))
        }

        pub fn get(&self) -> Option<Arc<dyn Porter + Send + Sync>> {
            self.0
                .get_or_init(|| RwLock::new(None))
                .read()
                .map_or_else(|_| None, |guard| guard.clone())
        }
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
    #[serde(rename_all = "snake_case")]
    pub struct Metadata {
        pub identifier: String,
        pub name: String,
        pub icon: Option<String>,
        pub version: String,
        pub author: String,
        pub description: String,
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
    #[serde(rename_all = "snake_case")]
    pub struct Config {
        pub all: Vec<Section>,
        pub archive: Vec<Section>,
        pub dir: Vec<Section>,
        pub executable: Vec<Section>,
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
    #[serde(rename_all = "snake_case")]
    pub struct Section {
        pub name: Option<String>,
        pub config: Vec<Input>,
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
    #[serde(rename_all = "snake_case")]
    pub struct Input {
        pub name: String,
        pub label: String,
        pub r#type: InputType,
        pub default: Option<Value>,
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
    #[serde(rename_all = "snake_case")]
    pub enum InputType {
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
    pub enum SelectType {
        Single,
        Multiple,
    }

    #[async_trait]
    pub trait Porter {
        async fn get_from_id(id: &str) -> Result<Self>
        where
            Self: Sized;

        fn id(&self) -> &str;

        fn script(&self) -> &str;

        async fn select(&self, entry_input: EntryInput) -> Result<HashMap<String, Value>>;

        async fn config(
            &self,
            entry_input: EntryInput,
            select_results: HashMap<String, Value>,
        ) -> Result<Config>;

        async fn plan_install(
            &self,
            entry_input: EntryInput,
            config_values: HashMap<String, Value>,
        ) -> Result<InstallOperation>;

        async fn plan_uninstall(&self, app_id: String) -> Result<UninstallOperation> {
            Ok(UninstallOperation {
                app_id,
                deriving: true,
                tasks: Vec::new(),
            })
        }

        async fn plan_update(&self, app_id: String) -> Result<UpdateOperation> {
            Ok(UpdateOperation {
                app_id,
                enabled: true,
                deriving: true,
                tasks: Vec::new(),
            })
        }

        async fn plan_modify(&self, app_id: String) -> Result<ModifyOperation> {
            Ok(ModifyOperation {
                app_id,
                enabled: true,
                deriving: true,
                tasks: Vec::new(),
            })
        }

        async fn plan_reintegrate(&self, app_id: String) -> Result<ReintegrateOperation> {
            Ok(ReintegrateOperation {
                app_id,
                enabled: true,
                deriving: true,
                tasks: Vec::new(),
            })
        }

        async fn plan_repair(&self, app_id: String) -> Result<RepairOperation> {
            Ok(RepairOperation {
                app_id,
                enabled: true,
                deriving: true,
                tasks: Vec::new(),
            })
        }
    }
}
