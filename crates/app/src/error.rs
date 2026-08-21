pub use appporter_shared::error::{ErrorCode, MapError};
use appporter_shared::{error::Display, impl_error_code, impl_from_unknown};

#[derive(Debug, Clone, Copy, Display)]
#[strum(serialize_all = "SCREAMING_SNAKE_CASE")]
pub enum Error {
    Unknown,

    ExecutableDirectoryNotFound,
    InvalidUtf8Path,
    TracingAlreadyInitialized,
    ContentLengthUnavailable,
    UrlFileNameUnavailable,
}

impl_error_code!(Error);
impl_from_unknown!(
    Error;

    serde_json::Error,
    std::io::Error,
    reqwest::Error,
);

pub(crate) type Result<T> = std::result::Result<T, Error>;
