pub mod app;
pub mod configs;
pub mod library;
pub mod operations;
pub mod utils;

pub mod prelude;

pub const SUPPORTED_EXTENSIONS: [&str; 8] = ["zip", "7z", "rar", "tar", "gz", "bz2", "xz", "cab"];

#[derive(Debug, serde::Serialize, specta::Type)]
pub struct Error {
    message: String,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl<E: Into<anyhow::Error>> From<E> for Error {
    fn from(err: E) -> Self {
        Error {
            message: err.into().to_string(),
        }
    }
}

pub type Result<T, E = Error> = std::result::Result<T, E>;

#[macro_export]
macro_rules! err {
    ($($arg:tt)*) => {{
        let anyhow_err = anyhow::anyhow!($($arg)*);
        $crate::Error::from(anyhow_err)
    }};
}
