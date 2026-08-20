use crate::prelude::*;
use appporter_shared::types::{ExecutableType, Scope};

pub trait Conv<T> {
    fn conv(self) -> T;
}

pub trait Identity {}

impl<T: Identity> Conv<Self> for Option<T> {
    fn conv(self) -> Self {
        self
    }
}

impl Identity for i32 {}
impl Identity for bool {}
impl Identity for ExecutableType {}
impl Identity for Scope {}

#[macro_export]
macro_rules! lit {
    ([$($body:tt)*]) => {
        $crate::lit_list!([] [] $($body)* ,)
    };
    ($($path:ident)::+ { $($body:tt)* }) => {
        $crate::lit_fields!([$($path)::+] [] [] $($body)* ,)
    };
    ($value:expr) => {
        $crate::conv::Conv::conv($value)
    };
}

#[macro_export]
macro_rules! lit_list {
    ([$($done:tt)*] [] $(,)?) => {
        vec![$($done)*]
    };
    ([$($done:tt)*] [$($cur:tt)+] , $($rest:tt)*) => {
        $crate::lit_list!([$($done)* $crate::lit!($($cur)+),] [] $($rest)*)
    };
    ([$($done:tt)*] [$($cur:tt)*] $token:tt $($rest:tt)*) => {
        $crate::lit_list!([$($done)*] [$($cur)* $token] $($rest)*)
    };
}

#[macro_export]
macro_rules! lit_fields {
    ([$($path:tt)*] [$($done:tt)*] [] $(,)?) => {
        $($path)* { $($done)* }
    };
    ([$($path:tt)*] [$($done:tt)*] [] .. $($rest:tt)+) => {
        $crate::lit_rest!([$($path)*] [$($done)*] [] $($rest)+)
    };
    ([$($path:tt)*] [$($done:tt)*] [$key:ident : $($cur:tt)+] , $($rest:tt)*) => {
        $crate::lit_fields!(
            [$($path)*] [$($done)* $key: $crate::lit!($($cur)+),] [] $($rest)*
        )
    };
    ([$($path:tt)*] [$($done:tt)*] [$($cur:tt)*] $token:tt $($rest:tt)*) => {
        $crate::lit_fields!([$($path)*] [$($done)*] [$($cur)* $token] $($rest)*)
    };
}

#[macro_export]
macro_rules! lit_rest {
    ([$($path:tt)*] [$($done:tt)*] [$($cur:tt)+] $(,)?) => {
        $($path)* { $($done)* ..$($cur)+ }
    };
    ([$($path:tt)*] [$($done:tt)*] [$($cur:tt)*] $token:tt $($rest:tt)*) => {
        $crate::lit_rest!([$($path)*] [$($done)*] [$($cur)* $token] $($rest)*)
    };
}

impl Conv<String> for &str {
    fn conv(self) -> String {
        String::from(self)
    }
}

impl Conv<Option<String>> for Option<&str> {
    fn conv(self) -> Option<String> {
        self.map(String::from)
    }
}

impl Conv<Option<PathBuf>> for Option<&str> {
    fn conv(self) -> Option<PathBuf> {
        self.map(PathBuf::from)
    }
}

impl<const N: usize> Conv<Vec<String>> for [&str; N] {
    fn conv(self) -> Vec<String> {
        self.into_iter().map(String::from).collect()
    }
}

impl Conv<Self> for bool {
    fn conv(self) -> Self {
        self
    }
}

