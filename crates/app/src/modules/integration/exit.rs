use crate::prelude::*;

#[derive(Debug, Error)]
pub enum ExitError {
    #[error("Failed to check temp directory metadata")]
    CheckMetadata(#[source] std::io::Error),
    #[error("Failed to remove temp directory")]
    RemoveTempDir(#[source] std::io::Error),
}

pub type ExitResult<T> = Result<T, ExitError>;

pub async fn exit(code: i32) -> ExitResult<()> {
    let temp_dir = std::env::temp_dir().join("UniPorter");
    if tokio::fs::metadata(&temp_dir)
        .await
        .map_err(ExitError::CheckMetadata)
        .is_ok()
    {
        tokio::fs::remove_dir_all(&temp_dir)
            .await
            .map_err(ExitError::RemoveTempDir)?;
    }
    std::process::exit(code);
}
