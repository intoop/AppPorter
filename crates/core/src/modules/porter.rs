pub use database::PorterDatabase;
pub use inner::{CURRENT_PORTER, Config, DynPorter, Metadata, Porter, PorterDto};

mod database;
pub mod js;

mod inner {
    use std::{
        collections::HashMap,
        fmt::Debug,
        sync::{Arc, RwLock},
    };

    use anyhow::Ok;
    use async_trait::async_trait;
    use serde_json::Value;
    use tokio::sync::Mutex;

    use crate::{
        entry::{Entries, EntryInput},
        operation::{
            InstallOperation, ModifyOperation, ReintegrateOperation, RepairOperation,
            UninstallOperation, UpdateOperation,
        },
        prelude::*,
    };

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
        pub(crate) identifier: String,
        pub(crate) name: String,
        pub(crate) icon: Option<String>,
        pub(crate) version: String,
        pub(crate) author: String,
        pub(crate) description: String,
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
    #[serde(rename_all = "snake_case")]
    pub struct PorterDto {
        pub(crate) metadata: Metadata,
        pub(crate) entries: Entries,
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Default)]
    #[serde(rename_all = "snake_case")]
    pub struct Config {
        pub(crate) all: Vec<Section>,
        pub(crate) archive: Vec<Section>,
        pub(crate) dir: Vec<Section>,
        pub(crate) executable: Vec<Section>,
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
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
        pub(crate) default: Option<Value>,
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

    #[async_trait]
    pub trait Porter: Send + Sync + Debug {
        async fn from_id(id: &str) -> Result<Self>
        where
            Self: Sized;

        fn id(&self) -> &str;

        fn script(&self) -> &str;

        fn metadata(&self) -> Metadata;

        fn entries(&self) -> Entries;

        fn to_dto(&self) -> PorterDto {
            PorterDto {
                metadata: self.metadata(),
                entries: self.entries(),
            }
        }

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

    pub type DynPorter = Box<dyn Porter>;
}
