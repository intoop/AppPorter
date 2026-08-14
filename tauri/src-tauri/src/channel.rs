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

pub(crate) mod optional_watch {
    use crate::prelude::*;
    use appporter_shared::channel::optional_watch;

    #[allow(dead_code)]
    pub(crate) fn forward<
        T1: 'static + Clone + Default + Send + AsRef<str> + Sync,
        T2: 'static + Clone + Default + Send + serde::Serialize + Sync,
    >(
        app_handle: AppHandle,
    ) -> optional_watch::Sender<(T1, T2)> {
        let (tx, mut rx) = optional_watch::new_none::<(T1, T2)>();

        tokio::spawn(async move {
            while let Some(msg) = rx.recv().await {
                let event_name = msg.0.as_ref().to_owned();
                if let Err(err) = app_handle.emit(&event_name, msg.1) {
                    tracing::error!(error = %err, event_name = %event_name, "failed to emit event");
                }
            }
        });

        tx
    }

    pub(crate) fn forward_with_name<
        T: 'static + Clone + Default + Send + serde::Serialize + Sync,
    >(
        app_handle: AppHandle,
        event_name: String,
    ) -> optional_watch::Sender<T> {
        let (tx, mut rx) = optional_watch::new_none::<T>();

        tokio::spawn(async move {
            loop {
                if let Some(msg) = rx.recv().await
                    && let Err(err) = app_handle.emit(&event_name, msg)
                {
                    tracing::error!(error = %err, event_name = %event_name, "failed to emit event");
                }
            }
        });

        tx
    }
}
