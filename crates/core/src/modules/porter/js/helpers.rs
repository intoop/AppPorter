use std::{fmt::Write as _, future::Future};

use rquickjs::{Ctx, Exception, Function, Object, Value};

use crate::prelude::*;

struct JsHelperDescriptor {
    js_name: &'static str,
    parse_json_result: bool,
    is_async: bool,
}

const JS_HELPERS: &[JsHelperDescriptor] = &[
    JsHelperDescriptor {
        js_name: "getFileMetadata",
        parse_json_result: true,
        is_async: true,
    },
    JsHelperDescriptor {
        js_name: "extractFile",
        parse_json_result: false,
        is_async: true,
    },
    JsHelperDescriptor {
        js_name: "getLibrary",
        parse_json_result: false,
        is_async: true,
    },
    JsHelperDescriptor {
        js_name: "joinPaths",
        parse_json_result: false,
        is_async: false,
    },
    JsHelperDescriptor {
        js_name: "generateAppId",
        parse_json_result: false,
        is_async: false,
    },
];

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

macro_rules! bind_async_string_helper {
    ($globals:expr, $js_ctx:expr, $name:literal, |$ctx:ident $(, $arg:ident : $arg_ty:ty)*| $body:expr) => {
        $globals.set(
            $name,
            Function::new(
                $js_ctx.clone(),
                move |$ctx: Ctx<'_>, $($arg: $arg_ty),*| -> rquickjs::Result<String> {
                    run_async_helper($ctx.clone(), async move { $body })
                },
            )?,
        )?;
    };
}

pub(super) fn register_helpers(js_ctx: &Ctx<'_>) -> Result<()> {
    let globals = js_ctx.globals();

    let console = Object::new(js_ctx.clone())?;
    console.set("log", Function::new(js_ctx.clone(), |_msg: String| {})?)?;
    globals.set("console", console)?;

    bind_async_string_helper!(globals, js_ctx, "getFileMetadata", |ctx, path: String| {
        crate::transaction::helper::get_file_metadata(&path)
            .await
            .map(|metadata| serde_json::to_string(&metadata).unwrap_or_else(|_| "{}".to_string()))
    });

    bind_async_string_helper!(
        globals,
        js_ctx,
        "extractFile",
        |ctx, archive_path: String, selected_path: String, password: Option<String>| {
            crate::transaction::helper::extract_file(
                &archive_path,
                &selected_path,
                password.as_deref(),
            )
            .await
            .map(|path| path.to_string_lossy().to_string())
        }
    );

    bind_async_string_helper!(globals, js_ctx, "getLibrary", |ctx,
                                                              library_path: Option<
        String,
    >| {
        crate::transaction::helper::get_library(library_path.as_deref())
            .await
            .map(|path| path.to_string_lossy().to_string())
    });

    globals.set(
        "joinPaths",
        Function::new(js_ctx.clone(), |path1: String, path2: String| -> String {
            crate::transaction::helper::join_paths(&path1, &path2)
                .to_string_lossy()
                .to_string()
        })?,
    )?;

    globals.set(
        "generateAppId",
        Function::new(js_ctx.clone(), |ctx: Ctx<'_>| -> rquickjs::Result<String> {
            appporter_utils::id::generate().map_err(|e| {
                ctx.throw(
                    Exception::from_message(ctx.clone(), &e.to_string())
                        .map_or_else(|_| Value::new_undefined(ctx.clone()), Exception::into_value),
                )
            })
        })?,
    )?;

    Ok(())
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
