#[cfg(windows)]
pub(crate) mod windows;
#[cfg(windows)]
pub(crate) use windows as definitions;

#[cfg(not(windows))]
pub(crate) mod definitions {
    crate::porter::helpers::define_helpers! {}
}

use std::{fmt::Write as _, future::Future};

use rquickjs::{Ctx, Exception, Value};

use crate::prelude::*;

struct JsHelperDescriptor {
    rust_name: &'static str,
    parse_json_result: bool,
    is_async: bool,
}

trait HelperTextResult {
    fn into_helper_text(self) -> String;
}

impl HelperTextResult for String {
    fn into_helper_text(self) -> String {
        self
    }
}

impl HelperTextResult for PathBuf {
    fn into_helper_text(self) -> String {
        self.to_string_lossy().into_owned()
    }
}

fn serialize_helper_result<T, E>(result: std::result::Result<T, E>) -> Result<String>
where
    T: Serialize,
    E: std::fmt::Display,
{
    result
        .map_err(|e| anyhow!(e.to_string()))
        .and_then(|value| serde_json::to_string(&value).map_err(anyhow::Error::from))
}

fn stringify_helper_result<T, E>(result: std::result::Result<T, E>) -> Result<String>
where
    T: HelperTextResult,
    E: std::fmt::Display,
{
    result
        .map(HelperTextResult::into_helper_text)
        .map_err(|e| anyhow!(e.to_string()))
}

fn helper_js_name(rust_name: &str) -> String {
    let mut result = String::new();
    let mut next_upper = false;

    for (i, c) in rust_name.chars().enumerate() {
        if c == '_' {
            next_upper = true;
        } else if next_upper {
            result.push(c.to_ascii_uppercase());
            next_upper = false;
        } else if i == 0 {
            result.push(c.to_ascii_lowercase());
        } else {
            result.push(c);
        }
    }

    result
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

macro_rules! is_json_bool {
    (json) => {
        true
    };
    (text) => {
        false
    };
}
use is_json_bool;

macro_rules! define_helper_function {
    (
        async fn $name:ident ( $($arg:ident : $ty:ty),* $(,)? ) -> $ret:ty $body:block
    ) => {
        #[specta::specta]
        pub(crate) async fn $name($($arg: $ty),*) -> $ret $body
    };
    (
        sync fn $name:ident ( $($arg:ident : $ty:ty),* $(,)? ) -> $ret:ty $body:block
    ) => {
        #[specta::specta]
        pub(crate) fn $name($($arg: $ty),*) -> $ret $body
    };
}
use define_helper_function;

macro_rules! adapt_helper_result {
    (json, $result:expr) => {
        crate::porter::helpers::serialize_helper_result($result)
    };
    (text, $result:expr) => {
        crate::porter::helpers::stringify_helper_result($result)
    };
}
use adapt_helper_result;

macro_rules! register_helper_internal {
    (async, $format:ident, $name:ident, $js_ctx:expr, ($($arg:ident : $ty:ty),*)) => {
        {
            let js_name = crate::porter::helpers::helper_js_name(stringify!($name));
            $js_ctx.globals().set(
                js_name.as_str(),
                rquickjs::Function::new($js_ctx.clone(), move |ctx: rquickjs::Ctx<'_>, $($arg: $ty),*| -> rquickjs::Result<String> {
                    crate::porter::helpers::run_async_helper(ctx.clone(), async move {
                        let result = $name($($arg),*).await;
                        crate::porter::helpers::adapt_helper_result!($format, result)
                    })
                })?
            )?;
        }
    };
    (sync, $format:ident, $name:ident, $js_ctx:expr, ($($arg:ident : $ty:ty),*)) => {
        {
            let js_name = crate::porter::helpers::helper_js_name(stringify!($name));
            $js_ctx.globals().set(
                js_name.as_str(),
                rquickjs::Function::new($js_ctx.clone(), move |ctx: rquickjs::Ctx<'_>, $($arg: $ty),*| -> rquickjs::Result<String> {
                    let result = $name($($arg),*);
                    let res: Result<String> = crate::porter::helpers::adapt_helper_result!($format, result);
                    res.map_err(|e: anyhow::Error| {
                        ctx.throw(
                            rquickjs::Exception::from_message(ctx.clone(), &e.to_string())
                                .map_or_else(|_| rquickjs::Value::new_undefined(ctx.clone()), rquickjs::Exception::into_value),
                        )
                    })
                })?
            )?;
        }
    };
}
use register_helper_internal;

macro_rules! define_helpers {
    (
        $(
            #[$format:ident]
            $kind:ident fn $name:ident ( $($arg:ident : $ty:ty),* $(,)? ) -> $ret:ty $body:block
        ),* $(,)?
    ) => {
        $(
            crate::porter::helpers::define_helper_function! {
                $kind fn $name($($arg: $ty),*) -> $ret $body
            }
        )*

        pub(super) const JS_HELPERS: &[crate::porter::helpers::JsHelperDescriptor] = &[
            $(
                crate::porter::helpers::JsHelperDescriptor {
                    rust_name: stringify!($name),
                    parse_json_result: crate::porter::helpers::is_json_bool!($format),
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
                crate::porter::helpers::register_helper_internal!($kind, $format, $name, js_ctx, ($($arg : $ty),*));
            )*

            Ok(())
        }

        pub(crate) fn collect_functions(
            types: &mut specta::TypeCollection,
        ) -> Vec<specta::datatype::Function> {
            specta::function::collect_functions![$($name),*](types)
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
        let js_name = helper_js_name(helper.rust_name);
        let _ = writeln!(script, "const __original{js_name} = globalThis.{js_name};");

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
            "globalThis.{js_name} = {async_prefix}function(...args) {{ try {{ return {parse_wrapper}{await_prefix}__original{js_name}(...args){parse_closer}; }} catch (error) {{ const message = error instanceof Error ? error.message : String(error); throw new Error({js_name:?} + ' failed: ' + message); }} }};"
        );
    }

    script
}

pub(super) fn build_types_module_script() -> String {
    let mut script = String::new();

    for helper in definitions::JS_HELPERS {
        let js_name = helper_js_name(helper.rust_name);
        let _ = writeln!(
            script,
            "export const {js_name} = (...args) => globalThis.{js_name}(...args);"
        );
    }

    script
}
