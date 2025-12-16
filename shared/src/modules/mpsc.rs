#[derive(Clone, Debug)]
pub struct OptionalSender<T>(pub Option<tokio::sync::mpsc::Sender<T>>);

impl<T> OptionalSender<T> {
    pub async fn send(&self, value: T) -> Result<(), tokio::sync::mpsc::error::SendError<T>> {
        if let Some(tx) = &self.0 {
            tx.send(value).await
        } else {
            Ok(())
        }
    }
}
