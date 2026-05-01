#[cfg(windows)]
#[path = "helpers/windows.rs"]
pub(super) mod definitions;

#[cfg(not(windows))]
pub(super) mod definitions {
    crate::porter::helpers::define_helpers! {}
}

use std::{fmt::Write as _, future::Future};

use rquickjs::{Ctx, Exception, Value};

use crate::prelude::*;

struct JsHelperDescriptor {
    js_name: &'static str,
    parse_json_result: bool,
    is_async: bool,
}

macro_rules! is_async_bool {
    (async) => {
        true
    };
    (sync) => {
        false
    };
}
use is_async_bool;

macro_rules! register_helper_internal {
    (async, $name:ident, $js_ctx:expr, ($($arg:ident : $ty:ty),*), $body:expr) => {
        $js_ctx.globals().set(
            stringify!($name),
            Function::new($js_ctx.clone(), move |ctx: Ctx<'_>, $($arg: $ty),*| -> rquickjs::Result<String> {
                crate::porter::helpers::run_async_helper(ctx.clone(), async move {
                    $body
                })
            })?
        )?;
    };
    (sync, $name:ident, $js_ctx:expr, ($($arg:ident : $ty:ty),*), $body:expr) => {
        $js_ctx.globals().set(
            stringify!($name),
            Function::new($js_ctx.clone(), move |ctx: Ctx<'_>, $($arg: $ty),*| -> rquickjs::Result<String> {
                let res: Result<String> = { $body };
                res.map_err(|e: anyhow::Error| {
                    ctx.throw(
                        rquickjs::Exception::from_message(ctx.clone(), &e.to_string())
                            .map_or_else(|_| rquickjs::Value::new_undefined(ctx.clone()), rquickjs::Exception::into_value),
                    )
                })
            })?
        )?;
    };
}
use register_helper_internal;

macro_rules! define_helpers {
    (
        $(
            $name:ident ( $($arg:ident : $ty:ty),* ) {
                $kind:ident,
                json: $is_json:literal,
                impl: $body:expr
            }
        ),* $(,)?
    ) => {
        pub(super) const JS_HELPERS: &[crate::porter::helpers::JsHelperDescriptor] = &[
            $(
                crate::porter::helpers::JsHelperDescriptor {
                    js_name: stringify!($name),
                    parse_json_result: $is_json,
                    is_async: crate::porter::helpers::is_async_bool!($kind),
                },
            )*
        ];

        pub(crate) fn register_helpers(js_ctx: &rquickjs::Ctx<'_>) -> anyhow::Result<()> {
            let globals = js_ctx.globals();

            let console = rquickjs::Object::new(js_ctx.clone())?;
            console.set("log", rquickjs::Function::new(js_ctx.clone(), |_msg: String| {})?)?;
            globals.set("console", console)?;

            $(
                crate::porter::helpers::register_helper_internal!($kind, $name, js_ctx, ($($arg : $ty),*), $body);
            )*

            Ok(())
        }
    };
}
use define_helpers;

fn run_async_helper<T, E, F>(ctx: Ctx<'_>, future: F) -> rquickjs::Result<T>
where
    E: std::fmt::Display,
    F: Future<Output = Result<T, E>>,
{
    tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async move {
            future.await.map_err(|error| {
                ctx.throw(
                    Exception::from_message(ctx.clone(), &error.to_string())
                        .map_or_else(|_| Value::new_undefined(ctx.clone()), Exception::into_value),
                )
            })
        })
    })
}

pub(super) fn build_helper_wrappers_script() -> String {
    let mut script = String::new();

    for helper in definitions::JS_HELPERS {
        let _ = writeln!(
            script,
            "const __original{0} = globalThis.{0};",
            helper.js_name
        );

        let async_prefix = if helper.is_async { "async " } else { "" };
        let parse_wrapper = if helper.parse_json_result {
            "JSON.parse("
        } else {
            ""
        };
        let parse_closer = if helper.parse_json_result { ")" } else { "" };
        let await_prefix = if helper.is_async { "await " } else { "" };

        let _ = writeln!(
            script,
            "globalThis.{0} = {1}function(...args) {{ return {2}{3}__original{0}(...args){4}; }};",
            helper.js_name, async_prefix, parse_wrapper, await_prefix, parse_closer
        );
    }

    script
}

pub(super) fn build_types_module_script() -> String {
    let mut script = String::new();

    for helper in definitions::JS_HELPERS {
        let _ = writeln!(
            script,
            "export const {0} = (...args) => globalThis.{0}(...args);",
            helper.js_name
        );
    }

    script
}
