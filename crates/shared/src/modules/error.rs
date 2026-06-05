use std::{fmt, result::Result};

use serde::Serialize;

pub trait ErrorCode: Copy + Serialize + fmt::Display {
    const UNKNOWN: Self;

    #[must_use]
    fn code(self) -> String {
        serde_json::to_value(self)
            .ok()
            .and_then(|value| value.as_str().map(str::to_owned))
            .unwrap_or_else(|| "UNKNOWN".to_owned())
    }

    fn from_error<E>(code: Self, error: E) -> Self
    where
        E: fmt::Debug,
    {
        tracing::error!(code = %code, error = ?error);
        code
    }

    fn log<T>(self) -> Result<T, Self> {
        tracing::error!(code = %self);
        Err(self)
    }

    fn fail_with<T, E>(code: Self, error: E) -> Result<T, Self>
    where
        E: fmt::Debug,
    {
        Err(Self::from_error(code, error))
    }
}

#[macro_export]
macro_rules! impl_error_code {
    ($error:ident) => {
        impl $crate::error::ErrorCode for $error {
            const UNKNOWN: Self = Self::Unknown;
        }

        impl std::fmt::Display for $error {
            fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str(&<$error as $crate::error::ErrorCode>::code(*self))
            }
        }

        impl std::error::Error for $error {}
    };
}

#[macro_export]
macro_rules! impl_error_code_helpers {
    ($visibility:vis $error:ident, $map_trait:ident, $option_trait:ident) => {
        $visibility trait $map_trait<T> {
            fn code(self, code: $error) -> std::result::Result<T, $error>;

            fn unknown(self) -> std::result::Result<T, $error>
            where
                Self: Sized,
            {
                self.code(<$error as $crate::error::ErrorCode>::UNKNOWN)
            }
        }

        impl<T, E> $map_trait<T> for std::result::Result<T, E>
        where
            E: std::fmt::Debug,
        {
            fn code(self, code: $error) -> std::result::Result<T, $error> {
                self.map_err(|error| <$error as $crate::error::ErrorCode>::from_error(code, error))
            }
        }

        $visibility trait $option_trait<T> {
            fn ok_code(self, code: $error) -> std::result::Result<T, $error>;
        }

        impl<T> $option_trait<T> for Option<T> {
            fn ok_code(self, code: $error) -> std::result::Result<T, $error> {
                self.ok_or(code)
            }
        }
    };
}

#[macro_export]
macro_rules! impl_from_unknown {
    ($error:ty; $($source:ty),* $(,)?) => {
        $(
            impl From<$source> for $error {
                fn from(error: $source) -> Self {
                    <$error as $crate::error::ErrorCode>::from_error(
                        <$error as $crate::error::ErrorCode>::UNKNOWN,
                        error,
                    )
                }
            }
        )*
    };
}

pub trait MapErrorCode<T, C>
where
    C: ErrorCode,
{
    fn code(self, code: C) -> Result<T, C>;

    fn unknown(self) -> Result<T, C>
    where
        Self: Sized,
    {
        self.code(C::UNKNOWN)
    }
}

impl<T, E, C> MapErrorCode<T, C> for Result<T, E>
where
    E: fmt::Debug,
    C: ErrorCode,
{
    fn code(self, code: C) -> Result<T, C> {
        self.map_err(|error| C::from_error(code, error))
    }
}

pub trait OptionErrorCode<T, C>
where
    C: ErrorCode,
{
    fn ok_code(self, code: C) -> Result<T, C>;
}

impl<T, C> OptionErrorCode<T, C> for Option<T>
where
    C: ErrorCode,
{
    fn ok_code(self, code: C) -> Result<T, C> {
        self.ok_or(code)
    }
}
