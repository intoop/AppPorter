pub use appporter_shared::error::{ErrorCode, MapError};
use appporter_shared::{error::Display, impl_error_code, impl_from_unknown};
use std::result;

#[derive(Debug, Clone, Copy, Display)]
#[strum(serialize_all = "SCREAMING_SNAKE_CASE")]
pub enum Error {
    Unknown,

    ExecutableDirectoryUnavailable,
}

impl_error_code!(Error);
impl_from_unknown!(
    Error;

    serde_json::Error,
    std::io::Error,
);

pub type Result<T> = result::Result<T, Error>;
