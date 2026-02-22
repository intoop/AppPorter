use std::sync::{OnceLock, RwLock, atomic::AtomicUsize};

use crate::prelude::*;

pub(crate) struct GlobalSender {
    pub(crate) sender: OnceLock<RwLock<OptionalSender<(String, f32)>>>,
    pub(crate) index: AtomicUsize,
}

pub(super) static SENDER: GlobalSender = GlobalSender {
    sender: OnceLock::new(),
    index: AtomicUsize::new(0),
};

impl GlobalSender {
    pub(super) fn set_sender(&self, sender: OptionalSender<(String, f32)>) -> Result<()> {
        self.sender
            .set(RwLock::new(sender))
            .map_err(|_| anyhow!("Failed to set progress sender"))
    }

    pub(super) fn set_index(&self, index: usize) {
        self.index
            .store(index, std::sync::atomic::Ordering::Relaxed);
    }

    pub(super) fn get(&self) -> OptionalSender<f32> {
        let full_sender = self.get_full();

        let (tx, mut rx) = tokio::sync::mpsc::channel(100);
        let index = self.index.load(std::sync::atomic::Ordering::Relaxed);

        tokio::spawn(async move {
            while let Some(msg) = rx.recv().await {
                let _ = full_sender
                    .send((format!("porter-operation_{index}"), msg))
                    .await;
            }
        });

        OptionalSender(Some(tx))
    }

    pub(super) fn get_full(&self) -> OptionalSender<(String, f32)> {
        self.sender
            .get_or_init(|| RwLock::new(None.into()))
            .read()
            .map_or_else(|_| None.into(), |guard| guard.clone())
    }
}

//#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
//#[serde(rename_all = "snake_case")]
//pub(super) enum ProgressTask {
//    Send { progress: f32 },
//}
//
//impl ProgressTask {
//    pub(super) async fn execute(&self) -> Result<()> {
//        match self {
//            ProgressTask::Send { progress } => {
//                let sender = SENDER.get();
//                let _ = sender.send(*progress).await;
//                Ok(())
//            }
//        }
//    }
//}
