use std::{
    sync::Mutex,
    time::{Duration, Instant},
};

use once_cell::sync::OnceCell;
use tauri::Wry;
use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, WPARAM},
        UI::WindowsAndMessaging::{
            CallWindowProcW, GWLP_WNDPROC, SetWindowLongPtrW, WM_SETTINGCHANGE, WNDPROC,
        },
    },
    core::PCWSTR,
};
use windows_registry::CURRENT_USER;

use crate::prelude::*;

static OLD_WNDPROC: OnceCell<WNDPROC> = OnceCell::new();
static LAST_THEME_CHANGE: Mutex<Option<Instant>> = Mutex::new(None);
static APP_HANDLE: OnceCell<AppHandle<Wry>> = OnceCell::new();

pub(crate) fn init_theme(handle: AppHandle<Wry>, window: &tauri::WebviewWindow) {
    APP_HANDLE.set(handle).ok();

    if let Ok(native) = window.hwnd() {
        let hwnd = HWND(native.0);
        unsafe {
            let old_proc =
                SetWindowLongPtrW(hwnd, GWLP_WNDPROC, (sub_wnd_proc as usize).cast_signed());
            OLD_WNDPROC
                .set(std::mem::transmute::<isize, WNDPROC>(old_proc))
                .ok();
        }
    }
}

#[command(async)]
#[specta]
pub(crate) fn get_accent_color() -> Result<String> {
    let key = CURRENT_USER.open(r"Software\Microsoft\Windows\DWM")?;
    let color = key.get_u32("AccentColor")?;

    let b = (color >> 16) & 0xFF;
    let g = (color >> 8) & 0xFF;
    let r = color & 0xFF;
    Ok(format!("#{r:02x}{g:02x}{b:02x}"))
}

fn handle_theme_change() {
    let Ok(mut last_change) = LAST_THEME_CHANGE.lock() else {
        return;
    };
    if let Some(last) = *last_change
        && last.elapsed() <= Duration::from_millis(500)
    {
        return;
    }
    *last_change = Some(Instant::now());
    drop(last_change);

    if let (Some(handle), Ok(color)) = (APP_HANDLE.get(), get_accent_color()) {
        handle.emit("theme-color-changed", color).ok();
    }
}

unsafe extern "system" fn sub_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_SETTINGCHANGE {
        let setting_changed = PCWSTR(lparam.0 as *const u16);
        if !setting_changed.is_null()
            && unsafe { setting_changed.to_string() }.is_ok_and(|name| name == "ImmersiveColorSet")
        {
            handle_theme_change();
        }
    }

    let old_proc = OLD_WNDPROC.get().copied().unwrap_or_default();
    unsafe { CallWindowProcW(old_proc, hwnd, msg, wparam, lparam) }
}
