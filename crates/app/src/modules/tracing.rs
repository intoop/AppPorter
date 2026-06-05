use std::sync::OnceLock;

use tracing_error::ErrorLayer;
use tracing_subscriber::{EnvFilter, layer::SubscriberExt as _, util::SubscriberInitExt as _};

use crate::prelude::*;

pub fn init() -> Result<()> {
    static LOG_GUARD: OnceLock<tracing_appender::non_blocking::WorkerGuard> = OnceLock::new();

    let log_dir = log_dir()?;
    std::fs::create_dir_all(&log_dir).unknown()?;

    let file_appender = tracing_appender::rolling::RollingFileAppender::builder()
        .rotation(tracing_appender::rolling::Rotation::DAILY)
        .filename_prefix("appporter")
        .filename_suffix("log")
        .build(&log_dir)
        .unknown()?;
    let (file_writer, guard) = tracing_appender::non_blocking(file_appender);

    if LOG_GUARD.set(guard).is_err() {
        return Err(AppError::TracingAlreadyInitialized);
    }

    let filter = match EnvFilter::try_from_default_env() {
        Ok(filter) => filter,
        Err(_) => EnvFilter::try_new(
            "info,appporter=debug,appporter_app=debug,appporter_core=debug,appporter_utils=debug,appporter_shared=debug",
        )
        .unknown()?,
    };

    let file_layer = tracing_subscriber::fmt::layer()
        .with_writer(file_writer)
        .with_ansi(false);

    #[cfg(debug_assertions)]
    tracing_subscriber::registry()
        .with(filter)
        .with(ErrorLayer::default())
        .with(file_layer)
        .with(tracing_subscriber::fmt::layer().with_writer(std::io::stderr))
        .try_init()
        .unknown()?;

    #[cfg(not(debug_assertions))]
    tracing_subscriber::registry()
        .with(filter)
        .with(ErrorLayer::default())
        .with(file_layer)
        .try_init()
        .unknown()?;

    Ok(())
}

fn log_dir() -> Result<PathBuf> {
    let exe_path = std::env::current_exe().unknown()?;
    let exe_dir = exe_path
        .parent()
        .ok_code(AppError::ExecutableDirectoryNotFound)?;

    Ok(exe_dir.join("logs"))
}
