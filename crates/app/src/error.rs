use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum AppError {
    #[error("Executable directory is unavailable")]
    ExecutableDirectoryUnavailable,
    #[error("Invalid UTF-8 path: {path}")]
    InvalidUtf8Path { path: std::path::PathBuf },
    #[error("PowerShell command failed: {stderr}")]
    PowerShellCommandFailed { stderr: String },
}
