use appporter_utils::config_file::ConfigFile;
use tokio::sync::{Mutex, OnceCell};

use crate::{
    entry::EntryInput,
    porter::{ConfigValues, PorterDto, SelectResults},
    prelude::*,
};

pub(crate) static DRAFTS: OnceCell<GlobalDrafts> = OnceCell::const_new();

#[derive(Debug)]
pub struct GlobalDrafts(Mutex<Drafts>);

impl GlobalDrafts {
    async fn global() -> Result<&'static Self> {
        DRAFTS.get_or_try_init(Self::init).await
    }

    async fn init() -> Result<Self> {
        let drafts = Drafts::read().await?;
        Ok(Self(Mutex::new(drafts)))
    }

    pub async fn list() -> Result<Drafts> {
        let drafts = Self::global().await?;
        let guard = drafts.0.lock().await;
        Ok(guard.list())
    }

    pub async fn add(draft: Draft) -> Result<()> {
        let drafts = Self::global().await?;
        let mut guard = drafts.0.lock().await;
        guard.add(draft).await
    }

    pub async fn update(id: &str, updated_draft: Draft) -> Result<()> {
        let drafts = Self::global().await?;
        let mut guard = drafts.0.lock().await;
        guard.update(id, updated_draft).await
    }

    pub async fn remove(id: &str) -> Result<()> {
        let drafts = Self::global().await?;
        let mut guard = drafts.0.lock().await;
        guard.remove(id).await
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Default)]
#[serde(rename_all = "snake_case")]
pub struct Drafts(Vec<Draft>);

impl Drafts {
    fn list(&self) -> Self {
        self.clone()
    }

    async fn add(&mut self, draft: Draft) -> Result<()> {
        let mut draft = draft.clone();
        if draft.id.is_empty() {
            draft.id = uuid::Uuid::new_v4().to_string();
        }
        self.0.push(draft);
        self.save().await
    }

    async fn update(&mut self, id: &str, updated_draft: Draft) -> Result<()> {
        if let Some(draft) = self.0.iter_mut().find(|i| i.id == id) {
            *draft = updated_draft;
        }

        self.save().await
    }

    async fn remove(&mut self, id: &str) -> Result<()> {
        self.0.retain(|i| i.id == id);
        self.save().await
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Default)]
#[serde(rename_all = "snake_case")]
pub struct Draft {
    pub(crate) id: String,

    pub(crate) porter: PorterDto,

    pub(crate) entry_input: Option<EntryInput>,
    pub(crate) select_results: Option<SelectResults>,
    pub(crate) config_values: Option<ConfigValues>,
}

#[async_trait]
impl ConfigFile for Drafts {
    fn get_file_path() -> Result<PathBuf> {
        Ok(std::env::current_exe()?
            .parent()
            .ok_or_else(|| anyhow!("Failed to get parent directory of current executable"))?
            .join("drafts.json"))
    }
}
