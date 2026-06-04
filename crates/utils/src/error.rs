use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum UtilsError {
    #[error("Archive extraction failed")]
    ArchiveExtractionFailed,
    #[error("Archive extraction failed: {details}")]
    ArchiveExtractionFailedWithDetails { details: String },
    #[error("Archive listing failed")]
    ArchiveListingFailed,
    #[error("Archive listing failed: {details}")]
    ArchiveListingFailedWithDetails { details: String },
    #[error("Archive was not found: {path}")]
    ArchiveNotFound { path: std::path::PathBuf },
    #[error("{stage} failed: {diagnostics}")]
    CompilationFailed {
        stage: &'static str,
        diagnostics: String,
    },
    #[error("Content length is unavailable")]
    ContentLengthUnavailable,
    #[error("{operation} failed: {stderr}")]
    ExternalCommandFailed {
        operation: &'static str,
        stderr: String,
    },
    #[error("Executable directory is unavailable")]
    ExecutableDirectoryUnavailable,
    #[error("Executable {name} was not found under {path}")]
    ExecutableNotFound {
        name: String,
        path: std::path::PathBuf,
    },
    #[error("File was not found: {path}")]
    FileNotFound { path: std::path::PathBuf },
    #[error("File extension is unavailable")]
    FileExtensionUnavailable,
    #[error("File name is unavailable")]
    FileNameUnavailable,
    #[error("Icon extraction failed: {details}")]
    IconExtractionFailed { details: String },
    #[error("Invalid path inside archive")]
    InvalidArchivePath,
    #[error("Invalid base64 data URL")]
    InvalidBase64DataUrl,
    #[error("Invalid UTF-8")]
    InvalidUtf8,
    #[error("No disks were detected")]
    NoDisksDetected,
    #[error("Parent directory is unavailable")]
    ParentDirectoryUnavailable,
    #[error("PE optional header is unavailable")]
    PeOptionalHeaderUnavailable,
    #[error("Process stderr is unavailable")]
    ProcessStderrUnavailable,
    #[error("Process stdout is unavailable")]
    ProcessStdoutUnavailable,
    #[error("Failed to rename {source_path} to {target_path}: {source}")]
    RenameFailed {
        source_path: std::path::PathBuf,
        target_path: std::path::PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("SID output could not be parsed")]
    SidOutputInvalid,
    #[error("Archive path is unsafe: {path}")]
    UnsafeArchivePath { path: std::path::PathBuf },
    #[error("Unsupported archive: {path}")]
    UnsupportedArchive { path: std::path::PathBuf },
    #[error("Unsupported icon format: {extension}")]
    UnsupportedIconFormat { extension: String },
    #[error("URL file name is unavailable")]
    UrlFileNameUnavailable,
    #[error("Wrong archive password")]
    WrongArchivePassword,
}
