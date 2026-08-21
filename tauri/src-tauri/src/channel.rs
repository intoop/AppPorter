pub(crate) mod watch {
    use crate::prelude::*;
    use tokio::sync::watch;

    pub(crate) fn forward_with_name<
        T: 'static + Clone + Default + Send + serde::Serialize + Sync,
    >(
        app_handle: AppHandle,
        event_name: String,
    ) -> watch::Sender<T> {
        let (tx, mut rx) = watch::channel(T::default());

        tokio::spawn(async move {
            loop {
                match rx.changed().await {
                    Ok(()) => {
                        let msg = rx.borrow().clone();
                        if let Err(err) = app_handle.emit(&event_name, msg) {
                            tracing::error!(error = %err, event_name = %event_name, "failed to emit event");
                        }
                    }
                    Err(err) => {
                        tracing::info!(error = %err, event_name = %event_name, "Sender dropped. Exiting receiver loop.");
                        break;
                    }
                }
            }
        });

        tx
    }
}
