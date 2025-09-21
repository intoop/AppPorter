#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

pub(crate) mod app;
pub(crate) mod core;
pub(crate) mod prelude;

use crate::{app::*, core::*};
use tauri::Manager;
use windows::Win32::{
    Foundation::HWND,
    UI::WindowsAndMessaging::{GWLP_USERDATA, GWLP_WNDPROC, SetWindowLongPtrW, WNDPROC},
};

#[tokio::main]
async fn main() -> Result<()> {
    if let Err(e) = run().await {
        eprintln!("Application error: {e}");
        exit(1).await?;
    }
    Ok(())
}

async fn run() -> Result<()> {
    Settings::initialize().await?;

    let builder = tauri_specta::Builder::<tauri::Wry>::new()
        .error_handling(tauri_specta::ErrorHandlingMode::Throw)
        .commands(tauri_specta::collect_commands![
            get_disks,
            flatten_tree,
            toggle_node_expansion,
            cli,
            register_context_menu,
            unregister_context_menu,
            elevate,
            exit,
            set_startup,
            remove_startup,
            get_accent_color,
            install,
            uninstall,
            repair,
            reinstall,
            modify,
            open_app,
            open_folder,
            open_registry,
            get_details,
            run_installer,
            convert_icon_to_base64,
            is_file,
            check_url,
            check_for_updates,
            build_file_tree,
            read_env,
            read_settings,
            save_settings,
            load_library,
            new_app,
            new_install_config,
            has_link,
            refresh_install_config,
            get_timestamp
        ]);

    #[cfg(debug_assertions)]
    builder
        .export(
            specta_typescript::Typescript::default()
                .bigint(specta_typescript::BigIntExportBehavior::BigInt),
            "../src/lib/bindings.ts",
        )
        .expect("Failed to export typescript bindings");

    tauri::Builder::default()
        .invoke_handler(builder.invoke_handler())
        .setup(move |app| {
            builder.mount_events(app);

            init_global_app_handle(app.handle().clone());

            let window = app
                .get_webview_window("main")
                .ok_or("Failed to get main window")?;

            let args: Vec<String> = std::env::args().collect();
            if !args.contains(&"--silent".to_owned()) {
                window.show()?;
                window.unminimize()?;
                window.set_focus()?;
            }

            let hwnd = window.hwnd().unwrap();
            let hwnd = HWND(hwnd.0);
            let state = Box::new(app.handle().clone());
            let state_ptr = Box::into_raw(state) as isize;
            unsafe {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr);
                let old_proc =
                    SetWindowLongPtrW(hwnd, GWLP_WNDPROC, sub_wnd_proc as usize as isize);
                OLD_WNDPROC
                    .set(std::mem::transmute::<isize, WNDPROC>(old_proc))
                    .unwrap();
            }

            Ok(())
        })
        .plugin(tauri_plugin_single_instance::init(move |app, args, _| {
            tokio::spawn(async move {
                CHANNEL.0.send(args).expect("Failed to send args");
            });

            let window = app.get_webview_window("main").expect("no main window");
            window.show().expect("window failed to show");
            window.unminimize().expect("window failed to unminimize");
            window.set_focus().expect("window failed to focus");
        }))
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_prevent_default::init())
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .run(tauri::generate_context!())?;
    Ok(())
}

#[derive(Debug, serde::Serialize, specta::Type)]
pub(crate) struct Error {
    message: String,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl<E: Into<anyhow::Error>> From<E> for Error {
    fn from(err: E) -> Self {
        Error {
            message: err.into().to_string(),
        }
    }
}

pub(crate) type Result<T, E = Error> = std::result::Result<T, E>;

#[macro_export]
macro_rules! err {
    ($($arg:tt)*) => {{
        let anyhow_err = anyhow::anyhow!($($arg)*);
        $crate::Error::from(anyhow_err)
    }};
}
