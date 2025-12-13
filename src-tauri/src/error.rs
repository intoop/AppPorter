#[derive(Debug, serde::Serialize, specta::Type)]
pub(crate) struct Error {
    pub(crate) message: String,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl<T> From<T> for Error
where
    T: std::error::Error + Send + Sync + 'static,
{
    fn from(err: T) -> Self {
        Error {
            message: err.to_string(),
        }
    }
}

impl From<Error> for anyhow::Error {
    fn from(err: Error) -> Self {
        anyhow::Error::msg(err.message)
    }
}

pub(crate) type Result<T, E = Error> = std::result::Result<T, E>;

pub(crate) trait Context<T> {
    fn context<C>(self, context: C) -> Result<T>
    where
        C: std::fmt::Display + Send + Sync + 'static;

    fn with_context<C, F>(self, f: F) -> Result<T>
    where
        C: std::fmt::Display + Send + Sync + 'static,
        F: FnOnce() -> C;
}

impl<T, E> Context<T> for std::result::Result<T, E>
where
    E: Into<anyhow::Error>,
{
    fn context<C>(self, context: C) -> Result<T>
    where
        C: std::fmt::Display + Send + Sync + 'static,
    {
        self.with_context(|| context)
    }

    fn with_context<C, F>(self, f: F) -> Result<T>
    where
        C: std::fmt::Display + Send + Sync + 'static,
        F: FnOnce() -> C,
    {
        self.map_err(|error| {
            let context = f();
            let source = error.into();
            Error {
                message: format!("{context}: {source}"),
            }
        })
    }
}

#[macro_export]
macro_rules! err {
    ($($arg:tt)*) => {{
        let msg = format!("{}", anyhow::anyhow!($($arg)*));
        $crate::error::Error { message: msg }
    }};
}
