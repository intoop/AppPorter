pub use database::PorterDatabase;
pub use inner::{CURRENT_PORTER, Config, Metadata, Porter};

mod database;
pub mod js;

mod inner {
    use std::{
        collections::HashMap,
        sync::{Arc, RwLock},
    };

    use anyhow::Ok;
    use async_trait::async_trait;
    use serde_json::Value;
    use tokio::sync::Mutex;

    use crate::{
        moderator::EntryInput,
        operation::{
            InstallOperation, ModifyOperation, ReintegrateOperation, RepairOperation,
            UninstallOperation, UpdateOperation,
        },
        prelude::*,
    };

    impl std::fmt::Debug for dyn Porter + Send + Sync {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("Porter(..)")
        }
    }

    type DynPorter = Box<dyn Porter + Send + Sync>;

    #[derive(Debug)]
    pub struct CurrentPorter(RwLock<Option<Arc<Mutex<DynPorter>>>>);

    pub static CURRENT_PORTER: CurrentPorter = CurrentPorter(RwLock::new(None));

    impl CurrentPorter {
        pub fn set(&self, porter: Option<DynPorter>) -> Result<()> {
            let mut guard = self
                .0
                .write()
                .map_err(|_| anyhow!("Failed to set current porter"))?;
            *guard = porter.map(|porter| Arc::new(Mutex::new(porter)));
            Ok(())
        }

        pub fn get(&self) -> Option<Arc<Mutex<DynPorter>>> {
            self.0.read().map_or_else(|_| None, |guard| guard.clone())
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

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Default)]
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

        async fn select(&mut self, entry_input: EntryInput) -> Result<HashMap<String, Value>>;

        async fn config(&mut self) -> Result<Config>;

        async fn plan_install(
            &mut self,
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
