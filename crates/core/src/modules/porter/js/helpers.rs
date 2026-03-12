use std::{fmt::Write as _, future::Future};

use rquickjs::{Ctx, Exception, Function, Object, Value};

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

macro_rules! register_helper_internal {
    (async, $name:ident, $js_ctx:expr, ($($arg:ident : $ty:ty),*), $body:expr) => {
        $js_ctx.globals().set(
            stringify!($name),
            Function::new($js_ctx.clone(), move |ctx: Ctx<'_>, $($arg: $ty),*| -> rquickjs::Result<String> {
                run_async_helper(ctx.clone(), async move {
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
                        Exception::from_message(ctx.clone(), &e.to_string())
                            .map_or_else(|_| Value::new_undefined(ctx.clone()), Exception::into_value),
                    )
                })
            })?
        )?;
    };
}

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
        const JS_HELPERS: &[JsHelperDescriptor] = &[
            $(
                JsHelperDescriptor {
                    js_name: stringify!($name),
                    parse_json_result: $is_json,
                    is_async: is_async_bool!($kind),
                },
            )*
        ];

        pub(super) fn register_helpers(js_ctx: &Ctx<'_>) -> Result<()> {
            let globals = js_ctx.globals();

            let console = Object::new(js_ctx.clone())?;
            console.set("log", Function::new(js_ctx.clone(), |_msg: String| {})?)?;
            globals.set("console", console)?;

            $(
                register_helper_internal!($kind, $name, js_ctx, ($($arg : $ty),*), $body);
            )*

            Ok(())
        }
    };
}

define_helpers! {
    getFileMetadata(path: String) {
        async,
        json: true,
        impl: {
            crate::transaction::helper::get_file_metadata(&path)
                .await
                .map(|metadata| serde_json::to_string(&metadata).unwrap_or_else(|_| "{}".to_string()))
                .map_err(anyhow::Error::msg)
        }
    },
    extractFile(archive_path: String, selected_path: String, password: Option<String>) {
        async,
        json: false,
        impl: {
            crate::transaction::helper::extract_file(&archive_path, &selected_path, password.as_deref())
                .await
                .map(|path| path.to_string_lossy().to_string())
                .map_err(anyhow::Error::msg)
        }
    },
    getLibrary(library_id: Option<String>) {
        async,
        json: false,
        impl: {
            crate::transaction::helper::get_library(library_id.as_deref())
                .await
                .map(|path| path.to_string_lossy().to_string())
                .map_err(anyhow::Error::msg)
        }
    },
    joinPaths(path1: String, path2: String) {
        sync,
        json: false,
        impl: {
            Ok(crate::transaction::helper::join_paths(&path1, &path2).to_string_lossy().to_string())
        }
    },
    generateAppId() {
        sync,
        json: false,
        impl: {
            crate::transaction::helper::generate_app_id().map_err(anyhow::Error::msg)
        }
    },
    selectPath(path: String) {
        async,
        json: false,
        impl: {
            crate::transaction::helper::select_path(&path)
                .await
                .map_err(anyhow::Error::msg)
        }
    },
    archiveSelectPath(path: String) {
        async,
        json: false,
        impl: {
            crate::transaction::helper::archive_select_path(&path)
                .await
                .map_err(anyhow::Error::msg)
        }
    }
}

fn run_async_helper<T, E, F>(ctx: Ctx<'_>, future: F) -> rquickjs::Result<T>
where
    E: std::fmt::Display,
    F: Future<Output = std::result::Result<T, E>>,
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

    for helper in JS_HELPERS {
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

    for helper in JS_HELPERS {
        let _ = writeln!(
            script,
            "export const {0} = (...args) => globalThis.{0}(...args);",
            helper.js_name
        );
    }

    script
}
