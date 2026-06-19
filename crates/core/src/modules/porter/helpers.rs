#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub(crate) use windows::{js_porter_helpers_rqjs, porter_helpers_specta};

#[cfg(not(windows))]
crate::porter::helpers::define_porter_helpers!(
    pub(crate) mod porter_helpers {}
);

macro_rules! define_porter_helpers {
    (
        pub(crate) mod $source_mod:ident {
            $($items:tt)*
        }
    ) => {
        pub(crate) mod $source_mod {
            $($items)*
        }

        crate::porter::helpers::define_porter_helpers_rqjs! {
            @collect
            $source_mod
            []
            $($items)*
        }

        crate::porter::helpers::define_porter_helpers_specta! {
            @collect
            $source_mod
            [;]
            $($items)*
        }
    };
}
use define_porter_helpers;

macro_rules! define_porter_helpers_specta {
    (@collect $source_mod:ident [$($functions:ident,)* ;]) => {
        pub(crate) fn porter_helpers_specta(
            types: &mut specta::TypeCollection,
        ) -> Vec<specta::datatype::Function> {
            specta::function::collect_functions![
                $($source_mod::$functions,)*
            ](types)
        }
    };

    (
        @collect
        $source_mod:ident
        [$($functions:ident,)* ;]
        #[specta::specta]
        $vis:vis async fn $name:ident(
            $($args:tt)*
        ) -> $ret:ty $body:block
        $($rest:tt)*
    ) => {
        crate::porter::helpers::define_porter_helpers_specta! {
            @collect
            $source_mod
            [$($functions,)* $name, ;]
            $($rest)*
        }
    };

    (
        @collect
        $source_mod:ident
        [$($functions:ident,)* ;]
        #[specta::specta]
        $vis:vis fn $name:ident(
            $($args:tt)*
        ) -> $ret:ty $body:block
        $($rest:tt)*
    ) => {
        crate::porter::helpers::define_porter_helpers_specta! {
            @collect
            $source_mod
            [$($functions,)* $name, ;]
            $($rest)*
        }
    };

    (@collect $source_mod:ident [$($functions:ident,)* ;] $item:item $($rest:tt)*) => {
        crate::porter::helpers::define_porter_helpers_specta! {
            @collect
            $source_mod
            [$($functions,)* ;]
            $($rest)*
        }
    };
}
use define_porter_helpers_specta;

macro_rules! define_porter_helpers_rqjs {
    (@collect $source_mod:ident [$($generated:tt)*]) => {
        #[allow(dead_code, unreachable_pub)]
        #[rquickjs::module(rename_vars = "camelCase", rename_types = "camelCase")]
        pub(crate) mod porter_helpers_rqjs {
            use rquickjs::{Ctx, Error, Result as JsResult, Value};
            use serde::Serialize;

            fn js_error(message: String) -> Error {
                Error::new_into_js_message("Rust", "JavaScript", message)
            }

            fn to_js_value<T>(ctx: Ctx<'_>, value: T) -> JsResult<Value<'_>>
            where
                T: Serialize,
            {
                rquickjs_serde::to_value(ctx, value).map_err(|e| js_error(e.to_string()))
            }

            $($generated)*
        }
    };

    (
        @collect
        $source_mod:ident
        [$($generated:tt)*]
        #[specta::specta]
        $vis:vis async fn $name:ident(
            $($arg:ident: $arg_ty:ty),* $(,)?
        ) -> std::result::Result<$ret:ty, String> $body:block
        $($rest:tt)*
    ) => {
        crate::porter::helpers::define_porter_helpers_rqjs! {
            @collect
            $source_mod
            [
                $($generated)*
                #[rquickjs::function]
                pub async fn $name(
                    ctx: Ctx<'_>
                    $(, $arg: $arg_ty)*
                ) -> JsResult<Value<'_>> {
                    let value = super::$source_mod::$name($($arg),*)
                        .await
                        .map_err(js_error)?;

                    to_js_value(ctx, value)
                }
            ]
            $($rest)*
        }
    };

    (
        @collect
        $source_mod:ident
        [$($generated:tt)*]
        #[specta::specta]
        $vis:vis fn $name:ident(
            $($arg:ident: $arg_ty:ty),* $(,)?
        ) -> std::result::Result<$ret:ty, String> $body:block
        $($rest:tt)*
    ) => {
        crate::porter::helpers::define_porter_helpers_rqjs! {
            @collect
            $source_mod
            [
                $($generated)*
                #[rquickjs::function]
                pub fn $name(
                    ctx: Ctx<'_>
                    $(
                        , $arg: $arg_ty
                    )*
                ) -> JsResult<Value<'_>> {
                    let value = super::$source_mod::$name($($arg),*).map_err(js_error)?;

                    to_js_value(ctx, value)
                }
            ]
            $($rest)*
        }
    };

    (
        @collect
        $source_mod:ident
        [$($generated:tt)*]
        #[specta::specta]
        $vis:vis async fn $name:ident(
            $($arg:ident: $arg_ty:ty),* $(,)?
        ) -> $ret:ty $body:block
        $($rest:tt)*
    ) => {
        crate::porter::helpers::define_porter_helpers_rqjs! {
            @collect
            $source_mod
            [
                $($generated)*
                #[rquickjs::function]
                pub async fn $name(
                    ctx: Ctx<'_>
                    $(, $arg: $arg_ty)*
                ) -> JsResult<Value<'_>> {
                    let value = super::$source_mod::$name($($arg),*).await;

                    to_js_value(ctx, value)
                }
            ]
            $($rest)*
        }
    };

    (
        @collect
        $source_mod:ident
        [$($generated:tt)*]
        #[specta::specta]
        $vis:vis fn $name:ident(
            $($arg:ident: $arg_ty:ty),* $(,)?
        ) -> $ret:ty $body:block
        $($rest:tt)*
    ) => {
        crate::porter::helpers::define_porter_helpers_rqjs! {
            @collect
            $source_mod
            [
                $($generated)*
                #[rquickjs::function]
                pub fn $name(
                    ctx: Ctx<'_>
                    $(
                        , $arg: $arg_ty
                    )*
                ) -> JsResult<Value<'_>> {
                    let value = super::$source_mod::$name($($arg),*);

                    to_js_value(ctx, value)
                }
            ]
            $($rest)*
        }
    };

    (@collect $source_mod:ident [$($generated:tt)*] $item:item $($rest:tt)*) => {
        crate::porter::helpers::define_porter_helpers_rqjs! {
            @collect
            $source_mod
            [$($generated)*]
            $($rest)*
        }
    };
}
use define_porter_helpers_rqjs;
