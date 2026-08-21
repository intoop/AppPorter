use std::{fmt, result::Result};
pub use strum::Display;

pub trait ErrorCode: Copy + fmt::Display {
    const UNKNOWN: Self;

    fn log<T>(self) -> Result<T, Self> {
        tracing::error!(code = %self);
        Err(self)
    }
}

pub trait MapError<T, C> {
    fn code(self, code: C) -> Result<T, C>;
}

impl<T, E, C> MapError<T, C> for Result<T, E>
where
    E: fmt::Debug,
    C: ErrorCode,
{
    fn code(self, code: C) -> Result<T, C> {
        self.map_err(|error| {
            tracing::error!(code = %code, error = ?error);
            code
        })
    }
}

impl<T, C> MapError<T, C> for Option<T>
where
    C: ErrorCode,
{
    fn code(self, code: C) -> Result<T, C> {
        self.map_or_else(|| code.log(), Ok)
    }
}

#[macro_export]
macro_rules! impl_error_code {
    ($error:ident) => {
        impl $crate::error::ErrorCode for $error {
            const UNKNOWN: Self = Self::Unknown;
        }

        impl std::error::Error for $error {}
    };
}

#[macro_export]
macro_rules! impl_from_wrapped {
    ($error:ty; $($variant:ident($source:ty)),* $(,)?) => {
        $(
            impl From<$source> for $error {
                fn from(error: $source) -> Self {
                    Self::$variant(error)
                }
            }
        )*
    };
}

#[macro_export]
macro_rules! impl_from_unknown {
    ($error:ty; $($source:ty),* $(,)?) => {
        $(
            impl From<$source> for $error {
                fn from(error: $source) -> Self {
                    let code = <$error as $crate::error::ErrorCode>::UNKNOWN;
                    ::tracing::error!(code = %code, error = ?error);
                    code
                }
            }
        )*
    };
}
