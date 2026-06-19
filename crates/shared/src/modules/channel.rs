pub mod optional_watch {
    use tokio::sync::watch;

    pub fn new<T: Clone>(init: T) -> (Sender<T>, Receiver<T>) {
        let (tx, rx) = watch::channel(init);

        (Sender(Some(tx)), Receiver(rx))
    }

    #[must_use]
    pub fn new_none<T: Clone + Default>() -> (Sender<T>, Receiver<T>) {
        let (tx, rx) = watch::channel(T::default());

        (Sender(Some(tx)), Receiver(rx))
    }

    #[derive(Debug, Clone)]
    pub struct Sender<T: Clone>(Option<watch::Sender<T>>);

    impl<T: Clone> Sender<T> {
        #[must_use]
        pub fn from(tx: watch::Sender<T>) -> Self {
            Self(Some(tx))
        }

        pub fn send(&self, value: T) {
            if let Some(tx) = &self.0 {
                let _ = tx.send(value);
            }
        }
    }

    #[derive(Debug, Clone)]
    pub struct Receiver<T: Clone>(watch::Receiver<T>);

    impl<T: Clone> Receiver<T> {
        pub async fn recv(&mut self) -> Option<T> {
            if self.0.changed().await.is_ok() {
                Some(self.0.borrow().clone())
            } else {
                None
            }
        }
    }
}
