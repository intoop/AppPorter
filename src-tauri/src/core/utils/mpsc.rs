use crate::prelude::*;

#[derive(Clone)]
pub(crate) struct OptionalSender<T>(pub(crate) Option<tokio::sync::mpsc::Sender<T>>);

impl<T> OptionalSender<T> {
    async fn send(&self, value: T) -> Result<(), tokio::sync::mpsc::error::SendError<T>> {
        if let Some(tx) = &self.0 {
            tx.send(value).await
        } else {
            Ok(())
        }
    }
}
