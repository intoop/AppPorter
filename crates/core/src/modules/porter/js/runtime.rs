use rquickjs::{
    Context, Module, Runtime,
    loader::{BuiltinLoader, BuiltinResolver},
};

use super::{Entries, Metadata, compile::to_js};
use crate::{prelude::*, transaction::Task};

fn setup_helper_functions(js_ctx: &rquickjs::Ctx) -> Result<()> {
    let globals = js_ctx.globals();

    let console = rquickjs::Object::new(js_ctx.clone())?;
    console.set(
        "log",
        rquickjs::Function::new(js_ctx.clone(), |msg: String| {
            println!("[JS]: {msg}");
        })?,
    )?;
    globals.set("console", console)?;

    globals.set(
        "getFileMetadata",
        rquickjs::Function::new(js_ctx.clone(), |path: String| -> String {
            let metadata = tokio::runtime::Runtime::new()
                .unwrap()
                .block_on(crate::transaction::helper::get_file_metadata(&path));
            serde_json::to_string(&metadata).unwrap()
        })?,
    )?;

    globals.set(
        "extract",
        rquickjs::Function::new(
            js_ctx.clone(),
            |archive_path: String, selected_path: String, password: Option<String>| -> String {
                let result = tokio::runtime::Runtime::new().unwrap().block_on(
                    crate::transaction::helper::extract(
                        &archive_path,
                        &selected_path,
                        password.as_deref(),
                    ),
                );
                result.to_string_lossy().to_string()
            },
        )?,
    )?;

    globals.set(
        "getLibrary",
        rquickjs::Function::new(js_ctx.clone(), |library_path: Option<String>| -> String {
            let result = tokio::runtime::Runtime::new().unwrap().block_on(
                crate::transaction::helper::get_library(library_path.as_deref()),
            );
            result.to_string_lossy().to_string()
        })?,
    )?;

    globals.set(
        "joinPaths",
        rquickjs::Function::new(js_ctx.clone(), |path1: String, path2: String| -> String {
            let result = tokio::runtime::Runtime::new()
                .unwrap()
                .block_on(crate::transaction::helper::join_paths(&path1, &path2));
            result.to_string_lossy().to_string()
        })?,
    )?;

    js_ctx.eval::<(), _>(
        r"
        const _getFileMetadata = globalThis.getFileMetadata;
        const _extract = globalThis.extract;
        const _getLibrary = globalThis.getLibrary;
        const _joinPaths = globalThis.joinPaths;

        globalThis.getFileMetadata = async function(path) {
            const json = _getFileMetadata(path);
            return JSON.parse(json);
        };

        globalThis.extract = async function(archive_path, selected_path, password) {
            return _extract(archive_path, selected_path, password);
        };

        globalThis.getLibrary = async function(library_path) {
            return _getLibrary(library_path);
        };

        globalThis.joinPaths = async function(path1, path2) {
            return _joinPaths(path1, path2);
        };
        ",
    )?;

    Ok(())
}

pub fn execute_porter(script: &str, func_name: &str) -> Result<Vec<Task>> {
    let resolver = BuiltinResolver::default();
    let loader = BuiltinLoader::default();
    let runtime = Runtime::new()?;
    runtime.set_loader(resolver, loader);

    let ctx = Context::full(&runtime)?;
    ctx.with(|js_ctx| -> Result<Vec<Task>> {
        setup_helper_functions(&js_ctx)?;

        let js_code = to_js(script)?;

        let module = Module::declare(js_ctx.clone(), "porter", js_code)?;
        let (module, promise) = module.eval()?;

        while js_ctx.execute_pending_job() {}
        promise.finish::<()>()?;

        let module_ns = module.namespace()?;
        let func: rquickjs::Function = module_ns.get(func_name)?;

        let result: rquickjs::Value = func.call(())?;

        let result = if result.is_promise() {
            let promise: rquickjs::Promise = result.into_promise().unwrap();
            while js_ctx.execute_pending_job() {}
            promise.finish::<rquickjs::Value>()?
        } else {
            result
        };

        let result_json: String = js_ctx
            .json_stringify(result)?
            .ok_or_else(|| anyhow!("Porter returned undefined"))?
            .to_string()?;

        let tasks: Vec<Task> = serde_json::from_str(&result_json)?;
        Ok(tasks)
    })
}

pub fn extract_metadata(script: &str) -> Result<Metadata> {
    let resolver = BuiltinResolver::default();
    let loader = BuiltinLoader::default();
    let runtime = Runtime::new()?;
    runtime.set_loader(resolver, loader);

    let ctx = Context::full(&runtime)?;
    ctx.with(|js_ctx| -> Result<Metadata> {
        let js_code = to_js(script)?;
        println!("{js_code}");

        let module = Module::declare(js_ctx.clone(), "porter", js_code)?;
        let (module, promise) = module.eval()?;

        while js_ctx.execute_pending_job() {}
        promise.finish::<()>()?;

        let module_ns = module.namespace()?;
        let metadata_val: rquickjs::Value = module_ns.get("metadata")?;

        let metadata_json: String = js_ctx
            .json_stringify(metadata_val)?
            .ok_or_else(|| anyhow!("metadata not found"))?
            .to_string()?;

        let metadata: Metadata = serde_json::from_str(&metadata_json)?;
        Ok(metadata)
    })
}

pub fn extract_entries(script: &str) -> Result<Entries> {
    let resolver = BuiltinResolver::default();
    let loader = BuiltinLoader::default();
    let runtime = Runtime::new()?;
    runtime.set_loader(resolver, loader);

    let ctx = Context::full(&runtime)?;
    ctx.with(|js_ctx| -> Result<Entries> {
        let js_code = to_js(script)?;

        let module = Module::declare(js_ctx.clone(), "porter", js_code)?;
        let (module, promise) = module.eval()?;

        while js_ctx.execute_pending_job() {}
        promise.finish::<()>()?;

        let module_ns = module.namespace()?;
        let entries_val: rquickjs::Value = module_ns.get("entries")?;

        let entries_json: String = js_ctx
            .json_stringify(entries_val)?
            .ok_or_else(|| anyhow!("entries not found"))?
            .to_string()?;

        let entries: Entries = serde_json::from_str(&entries_json)?;
        Ok(entries)
    })
}

#[test]
fn test_extract_metadata() {
    let script = r#"
    export const metadata = {
    name: "Portable Apps",
    icon: null,
    version: "1.0.0",
    author: "intoop",
    description: "Managing portable apps",
} as const;"#;

    let metadata =
        extract_metadata(script).unwrap_or_else(|e| panic!("Failed to extract metadata: {:?}", e));
    assert_eq!(metadata.name, "Portable Apps");
    assert_eq!(metadata.version, "1.0.0");
    assert_eq!(metadata.author, "intoop");
    assert_eq!(metadata.description, "Managing portable apps");
}

#[test]
fn test_extract_entries() {
    let script = r#"
    export const entries = {
        archive: {
            enable_select: true,
            folder_only: false,
            filter_extensions: ["exe", "zip"],
            select_extensions: ["*"],
        },
        dir: {
            enable_select: false,
            folder_only: true,
            filter_extensions: [],
            select_extensions: [],
        },
        executable: {},
    } as const;"#;

    let entries =
        extract_entries(script).unwrap_or_else(|e| panic!("Failed to extract entries: {:?}", e));

    assert!(entries.archive.enable_select);
    assert!(!entries.archive.folder_only);
    assert_eq!(entries.archive.filter_extensions.len(), 2);
    assert_eq!(entries.archive.filter_extensions[0], "exe");
    assert_eq!(entries.archive.filter_extensions[1], "zip");

    assert!(!entries.dir.enable_select);
    assert!(entries.dir.folder_only);
}

#[test]
fn test_extract_metadata_with_null_icon() {
    let script = r#"
    export const metadata = {
        name: "Test App",
        icon: null,
        version: "2.0.0",
        author: "test_author",
        description: "test description",
    } as const;"#;

    let metadata =
        extract_metadata(script).unwrap_or_else(|e| panic!("Failed to extract metadata: {:?}", e));
    assert_eq!(metadata.name, "Test App");
    assert_eq!(metadata.icon, None);
}

#[test]
fn test_extract_full_porter_script() {
    let script = r#"
    export const metadata = {
        name: "Full Porter",
        icon: null,
        version: "1.5.0",
        author: "porter_dev",
        description: "Full featured porter",
    } as const;

    export const entries = {
        archive: {
            enable_select: true,
            folder_only: false,
            filter_extensions: ["exe", "msi"],
            select_extensions: ["*"],
        },
        dir: {
            enable_select: true,
            folder_only: false,
            filter_extensions: ["exe"],
            select_extensions: ["*"],
        },
        executable: {},
    } as const;"#;

    let metadata =
        extract_metadata(script).unwrap_or_else(|e| panic!("Failed to extract metadata: {:?}", e));
    assert_eq!(metadata.name, "Full Porter");
    assert_eq!(metadata.version, "1.5.0");

    let entries =
        extract_entries(script).unwrap_or_else(|e| panic!("Failed to extract entries: {:?}", e));
    assert!(entries.archive.enable_select);
    assert!(entries.dir.enable_select);
}

#[test]
fn test_execute_porter_simple_install() {
    let script = r#"
    export const metadata = {
        name: "Test Porter",
        icon: null,
        version: "1.0.0",
        author: "test",
        description: "test",
    } as const;

    export async function install(entry_input, config_input, app_id) {
        return [
            {
                "dir.copy": {
                    from: "/source",
                    to: "/dest",
                }
            }
        ];
    }"#;

    let tasks = execute_porter(script, "install")
        .unwrap_or_else(|e| panic!("Failed to execute porter: {:?}", e));

    assert_eq!(tasks.len(), 1);
}

#[test]
fn test_execute_porter_multiple_tasks() {
    let script = r#"
    export const metadata = {
        name: "Multi Task Porter",
        icon: null,
        version: "1.0.0",
        author: "test",
        description: "test",
    } as const;

    export async function install(entry_input, config_input, app_id) {
        return [
            {
                "dir.copy": {
                    from: "/source1",
                    to: "/dest1",
                }
            },
            {
                "dir.move": {
                    from: "/source2",
                    to: "/dest2",
                }
            },
            {
                "shortcut.create": {
                    shortcut_dir_path: "desktop",
                    shortcut_name: "MyApp",
                    shortcut_icon_path: null,
                    target_path: "/path/to/app.exe",
                }
            }
        ];
    }"#;

    let tasks = execute_porter(script, "install")
        .unwrap_or_else(|e| panic!("Failed to execute porter: {:?}", e));

    println!("Extracted tasks: {:?}", tasks);

    assert_eq!(tasks.len(), 3);
}
