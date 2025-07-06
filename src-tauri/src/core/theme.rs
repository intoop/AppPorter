use anyhow::Result;
use once_cell::sync::OnceCell;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use tauri::{AppHandle, Emitter, Wry};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    CallWindowProcW, GWLP_USERDATA, SetWindowLongPtrW, WM_DESTROY, WM_SETTINGCHANGE, WNDPROC,
};
use windows::core::PCWSTR;
use windows_registry::CURRENT_USER;

pub static OLD_WNDPROC: OnceCell<WNDPROC> = OnceCell::new();
static LAST_THEME_CHANGE_TIME: AtomicU64 = AtomicU64::new(0);
static GLOBAL_APP_HANDLE: OnceCell<Mutex<Option<AppHandle<Wry>>>> = OnceCell::new();

pub struct AppState {
    pub app_handle: AppHandle<Wry>,
}

pub fn init_global_app_handle(handle: AppHandle<Wry>) {
    GLOBAL_APP_HANDLE.set(Mutex::new(Some(handle))).unwrap();
}

pub fn get_accent_color() -> Result<String> {
    let key = CURRENT_USER.open(r"Software\Microsoft\Windows\DWM")?;
    let color = key.get_u32("AccentColor")?;

    let b = (color >> 16) & 0xFF;
    let g = (color >> 8) & 0xFF;
    let r = color & 0xFF;
    println!("#{r:02x}{g:02x}{b:02x}");
    Ok(format!("#{r:02x}{g:02x}{b:02x}"))
}

#[allow(clippy::missing_safety_doc)]
pub unsafe extern "system" fn sub_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let old_wndproc = OLD_WNDPROC.get().unwrap();

    match msg {
        WM_SETTINGCHANGE => {
            let setting_changed = PCWSTR(lparam.0 as *const u16);
            if !setting_changed.is_null() {
                let setting_name = unsafe { setting_changed.to_string().unwrap_or_default() };
                if setting_name == "ImmersiveColorSet" {
                    let current_time = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_millis() as u64;

                    let last_time = LAST_THEME_CHANGE_TIME.load(Ordering::SeqCst);
                    if current_time - last_time > 500 {
                        LAST_THEME_CHANGE_TIME.store(current_time, Ordering::SeqCst);
                        if let Some(global_handle) = GLOBAL_APP_HANDLE.get() {
                            if let Ok(handle_guard) = global_handle.lock() {
                                if let Some(app_handle) = handle_guard.as_ref() {
                                    if let Ok(color) = get_accent_color() {
                                        let _ = app_handle.emit("theme-color-changed", color);
                                    }
                                }
                            }
                        }
                    }
                }
            }
            unsafe { CallWindowProcW(*old_wndproc, hwnd, msg, wparam, lparam) }
        }
        WM_DESTROY => {
            let ptr = unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0) };
            if ptr != 0 {
                let _ = unsafe { Box::from_raw(ptr as *mut AppState) };
            }
            unsafe { CallWindowProcW(*old_wndproc, hwnd, msg, wparam, lparam) }
        }
        _ => unsafe { CallWindowProcW(*old_wndproc, hwnd, msg, wparam, lparam) },
    }
}
