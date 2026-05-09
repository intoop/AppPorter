use appporter_utils::config_file::ConfigFile;
use tokio::sync::{Mutex, OnceCell};

use crate::{
    entry::EntryInput,
    porter::{ConfigValues, PorterDto, SelectResults},
    prelude::*,
};

pub(crate) static QUEUE: OnceCell<GlobalQueue> = OnceCell::const_new();

#[derive(Debug)]
pub(crate) struct GlobalQueue(Mutex<Queue>);

impl GlobalQueue {
    pub(crate) async fn global() -> Result<&'static Self> {
        QUEUE.get_or_try_init(Self::init).await
    }

    async fn init() -> Result<Self> {
        let queue = Queue::read().await.unwrap_or_default();
        Ok(Self(Mutex::new(queue)))
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Default)]
#[serde(rename_all = "snake_case")]
pub(crate) struct Queue(Vec<Draft>);

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Default)]
#[serde(rename_all = "snake_case")]
pub(crate) struct Draft {
    pub(crate) porter: PorterDto,

    pub(crate) entry_input: Option<EntryInput>,
    pub(crate) select_results: Option<SelectResults>,
    pub(crate) config_values: Option<ConfigValues>,
}

#[async_trait]
impl ConfigFile for Queue {
    fn get_file_path() -> Result<PathBuf> {
        Ok(std::env::current_exe()?
            .parent()
            .ok_or(anyhow!(
                "Failed to get parent directory of current executable"
            ))?
            .join("queue.json"))
    }
}
