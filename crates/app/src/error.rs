pub use appporter_shared::error::{ErrorCode, MapError};
use appporter_shared::{error::Display, impl_error_code, impl_from_unknown, impl_from_wrapped};

#[derive(Debug, Clone, Copy, Display)]
#[strum(serialize_all = "SCREAMING_SNAKE_CASE")]
pub enum Error {
    Unknown,

    #[strum(to_string = "{0}")]
    Utils(appporter_utils::error::Error),

    ExecutableDirectoryNotFound,
    InvalidUtf8Path,
    TracingAlreadyInitialized,
    ContentLengthUnavailable,
    UrlFileNameUnavailable,
}

impl_error_code!(Error);
impl_from_wrapped!(
    Error;

    Utils(appporter_utils::error::Error),
);
impl_from_unknown!(
    Error;

    std::io::Error,
    reqwest::Error,
);

pub(crate) type Result<T> = std::result::Result<T, Error>;
