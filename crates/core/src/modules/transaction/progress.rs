use std::sync::{OnceLock, RwLock};

use crate::prelude::*;

pub(crate) struct GlobalSender(pub(super) OnceLock<RwLock<OptionalSender<u32>>>);

pub(super) static SENDER: GlobalSender = GlobalSender(OnceLock::new());

impl GlobalSender {
    pub(super) fn set(&self, sender: OptionalSender<u32>) -> Result<()> {
        self.0
            .set(RwLock::new(sender))
            .map_err(|_| anyhow!("Failed to set progress sender"))
    }

    pub(super) fn get(&self) -> OptionalSender<u32> {
        #[allow(clippy::expect_used)]
        self.0
            .get_or_init(|| RwLock::new(None.into()))
            .read()
            .expect("Failed to read progress sender lock")
            .clone()
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(super) enum ProgressTask {
    Send { progress: u32 },
}

impl ProgressTask {
    pub(super) async fn execute(&self) -> Result<()> {
        match self {
            ProgressTask::Send { progress } => {
                let sender = SENDER.get();
                let _ = sender.send(*progress).await;
                Ok(())
            }
        }
    }
}
