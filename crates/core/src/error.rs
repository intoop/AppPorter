use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum CoreError {
    #[error("Executable directory is unavailable")]
    ExecutableDirectoryUnavailable,
    #[error("Invalid UTF-8 path: {path}")]
    InvalidUtf8Path { path: std::path::PathBuf },
    #[error("{name}: {message}")]
    JavaScriptException { name: String, message: String },
    #[error("{name}: {message}\n{stack}")]
    JavaScriptExceptionWithStack {
        name: String,
        message: String,
        stack: String,
    },
    #[error("Progress state is unavailable")]
    ProgressStateUnavailable,
    #[error("Shortcut path is unavailable")]
    ShortcutPathUnavailable,
}
