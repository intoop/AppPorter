#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use crate::prelude::*;
use app_porter_lib::{commands, configs::*, core::*};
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
    let libraries = load_libraries().await?;

    Env::read().await?;
    Settings::initialize().await?;

    tauri::Builder::default()
        .setup(|app| {
            theme::init_global_app_handle(app.handle().clone());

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
            let state = Box::new(AppState {
                app_handle: app.handle().clone(),
            });
            let state_ptr = Box::into_raw(state) as isize;
            unsafe {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr);
                let old_proc =
                    SetWindowLongPtrW(hwnd, GWLP_WNDPROC, sub_wnd_proc as usize as isize);
                OLD_WNDPROC
                    .set(std::mem::transmute::<isize, WNDPROC>(old_proc))
                    .unwrap();
            }

            let handle = app.handle().clone();
            tokio::spawn(async move {
                if let Err(e) = start_websocket_server(&handle).await {
                    eprintln!("WebSocket server error: {e}");
                }
            });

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
        .invoke_handler(tauri::generate_handler![commands::exec])
        .run(tauri::generate_context!())?;
    Ok(())
}
