use anyhow::Result;
use once_cell::sync::OnceCell;
use tauri::{AppHandle, Emitter, Wry};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    CallWindowProcW, GWLP_USERDATA, SetWindowLongPtrW, WM_DESTROY, WM_SETTINGCHANGE, WNDPROC,
};
use windows::core::PCWSTR;
use windows_registry::CURRENT_USER;

pub static OLD_WNDPROC: OnceCell<WNDPROC> = OnceCell::new();

pub struct AppState {
    pub app_handle: AppHandle<Wry>,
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
            if !setting_changed.is_null()
                && unsafe { setting_changed.to_string().unwrap_or_default() == "ImmersiveColorSet" }
            {
                println!("System accent color changed!");
                let ptr = unsafe {
                    windows::Win32::UI::WindowsAndMessaging::GetWindowLongPtrW(hwnd, GWLP_USERDATA)
                };
                let state = unsafe { &*(ptr as *const AppState) };
                if let Ok(color) = get_accent_color() {
                    let _ = state.app_handle.emit("theme-color-changed", color);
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
