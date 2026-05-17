use std::fmt::Write as _;

use anyhow::Context as _;
use rquickjs::{
    AsyncContext, AsyncRuntime, Ctx, Module, Object,
    loader::{BuiltinLoader, BuiltinResolver},
};

use crate::{
    porter::helpers::{
        build_helper_wrappers_script, build_types_module_script, definitions::register_helpers,
    },
    prelude::*,
};

pub(super) struct JsRuntime {
    pub(super) context: AsyncContext,
}

pub(super) trait JsCtxExt<'js> {
    fn e<T>(&self, result: rquickjs::Result<T>) -> Result<T>;
}

impl<'js> JsCtxExt<'js> for Ctx<'js> {
    fn e<T>(&self, result: rquickjs::Result<T>) -> Result<T> {
        result.map_err(|err| {
            if matches!(err, rquickjs::Error::Exception)
                && let Some(exception) = self.catch().into_object()
            {
                let name: String = exception.get("name").unwrap_or_else(|_| "Error".to_owned());
                let message: String = exception
                    .get("message")
                    .unwrap_or_else(|_| "Unknown error".to_owned());
                let stack: String = exception.get("stack").unwrap_or_default();

                if stack.is_empty() {
                    return anyhow!("{name}: {message}");
                }
                return anyhow!("{name}: {message}\n{stack}");
            }
            anyhow!(err)
        })
    }
}

impl JsRuntime {
    pub(super) async fn new() -> Result<Self> {
        let resolver = BuiltinResolver::default();
        let loader = BuiltinLoader::default();
        let runtime = AsyncRuntime::new().context("Failed to create QuickJS runtime")?;
        runtime.set_loader(resolver, loader).await;
        let context = AsyncContext::full(&runtime)
            .await
            .context("Failed to create QuickJS context")?;
        Ok(Self { context })
    }

    pub(super) async fn with<F, R>(&self, f: F) -> R
    where
        F: for<'js> FnOnce(Ctx<'js>) -> R + Send,
        R: Send,
    {
        self.context.with(f).await
    }
}

pub(super) fn load_porter_module<'js>(
    js_ctx: &Ctx<'js>,
    porter_script: &str,
    with_helpers: bool,
) -> Result<Object<'js>> {
    if with_helpers {
        register_helpers(js_ctx)?;

        let wrappers_script = build_helper_wrappers_script();
        js_ctx.e(js_ctx.eval::<(), _>(wrappers_script.as_str()))?;
    }

    let sdk_module = build_types_module_script();

    let module = js_ctx.e(Module::declare(
        js_ctx.clone(),
        "porter-sdk",
        sdk_module.as_str(),
    ))?;
    let (_module, promise) = js_ctx.e(module.eval())?;
    while js_ctx.execute_pending_job() {}
    js_ctx.e(promise.finish::<()>())?;

    let transformed = transform_porter_sdk_imports(porter_script);

    let module = js_ctx.e(Module::declare(js_ctx.clone(), "porter", transformed))?;
    let (module, promise) = js_ctx.e(module.eval())?;

    while js_ctx.execute_pending_job() {}
    js_ctx.e(promise.finish::<()>())?;

    js_ctx.e(module.namespace())
}

fn transform_porter_sdk_imports(porter_script: &str) -> String {
    let mut transformed = String::with_capacity(porter_script.len());
    let mut import_statement = String::new();
    let mut import_indent = String::new();

    for line in porter_script.lines() {
        let trimmed = line.trim_start();

        if import_statement.is_empty() && trimmed.starts_with("import ") {
            import_indent = line.chars().take_while(|c| c.is_whitespace()).collect();
            import_statement.push_str(line);

            if trimmed.ends_with(';') || trimmed.contains(" from ") {
                push_transformed_import(&mut transformed, &import_statement, &import_indent);
                import_statement.clear();
                import_indent.clear();
            } else {
                import_statement.push('\n');
            }

            continue;
        }

        if !import_statement.is_empty() {
            import_statement.push_str(line);

            if trimmed.ends_with(';') || trimmed.contains(" from ") {
                push_transformed_import(&mut transformed, &import_statement, &import_indent);
                import_statement.clear();
                import_indent.clear();
            } else {
                import_statement.push('\n');
            }

            continue;
        }

        transformed.push_str(line);
        transformed.push('\n');
    }

    if !import_statement.is_empty() {
        push_transformed_import(&mut transformed, &import_statement, &import_indent);
    }

    transformed
}

fn push_transformed_import(transformed: &mut String, import_statement: &str, indent: &str) {
    if import_statement.contains("\"porter-sdk\"") || import_statement.contains("'porter-sdk'") {
        if import_statement.trim_start().starts_with("import type ") {
            return;
        }

        if let Some(bindings) = porter_sdk_bindings(import_statement)
            && !bindings.is_empty()
        {
            let _ = writeln!(transformed, "{indent}const {{ {bindings} }} = globalThis;");
        }

        return;
    }

    transformed.push_str(import_statement);
    if !import_statement.ends_with('\n') {
        transformed.push('\n');
    }
}

fn porter_sdk_bindings(import_statement: &str) -> Option<String> {
    let start = import_statement.find('{')?;
    let end = import_statement.rfind('}')?;

    let bindings = import_statement[start + 1..end]
        .split(',')
        .filter_map(|item| {
            let item = item.trim();

            if item.is_empty() || item.starts_with("type ") {
                return None;
            }

            item.split_once(" as ")
                .map(|(name, alias)| format!("{}: {}", name.trim(), alias.trim()))
                .or_else(|| Some(item.to_owned()))
        })
        .collect::<Vec<_>>()
        .join(", ");

    Some(bindings)
}
