use std::sync::{OnceLock, RwLock};

use super::{TransactionError, TransactionResult};
use crate::prelude::*;

pub(crate) struct GlobalSender(pub(super) OnceLock<RwLock<OptionalSender<u32>>>);

pub(super) static SENDER: GlobalSender = GlobalSender(OnceLock::new());

impl GlobalSender {
    pub(super) fn set(&self, sender: OptionalSender<u32>) -> TransactionResult<()> {
        self.0
            .set(RwLock::new(sender))
            .map_err(|_| TransactionError::SetProgressSender)
    }

    pub(super) fn get(&self) -> OptionalSender<u32> {
        self.0
            .get_or_init(|| RwLock::new(None.into()))
            .read()
            .unwrap_or_else(|e| panic!("Failed to read progress sender: {}", e))
            .clone()
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(super) enum ProgressTask {
    Send { progress: u32 },
}

impl ProgressTask {
    pub(super) async fn execute(&self) -> TransactionResult<()> {
        match self {
            ProgressTask::Send { progress } => {
                let sender = SENDER.get();
                sender.send(*progress).await;
                Ok(())
            }
        }
    }
}
