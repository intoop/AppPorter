use tokio::sync::watch::{Receiver, Sender};

#[derive(Debug, Clone)]
pub struct OptionalSender<T: Clone>(pub Option<Sender<Option<T>>>);

impl<T: Clone> OptionalSender<T> {
    pub fn new(init: T) -> (Self, OptionalReceiver<T>) {
        let (tx, rx) = tokio::sync::watch::channel(Some(init));

        (Self(Some(tx)), OptionalReceiver(rx))
    }

    pub fn new_none() -> (Self, OptionalReceiver<T>) {
        let (tx, rx) = tokio::sync::watch::channel(None);

        (Self(Some(tx)), OptionalReceiver(rx))
    }

    pub fn send(&self, value: T) {
        if let Some(tx) = &self.0 {
            let _ = tx.send(Some(value));
        }
    }
}

#[derive(Debug, Clone)]
pub struct OptionalReceiver<T: Clone>(Receiver<Option<T>>);

impl<T: Clone> OptionalReceiver<T> {
    pub async fn recv(&mut self) -> Option<T> {
        if self.0.changed().await.is_ok() {
            self.0.borrow().clone()
        } else {
            None
        }
    }
}
