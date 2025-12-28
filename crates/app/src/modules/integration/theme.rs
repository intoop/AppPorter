use std::{
    sync::Mutex,
    time::{Duration, Instant},
};

use once_cell::sync::OnceCell;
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

#[derive(Debug, Error)]
pub enum ThemeError {
    #[error("Failed to open registry key")]
    OpenKey { message: String },
    #[error("Failed to get registry value")]
    GetValue { message: String },
}

pub type ThemeResult<T> = Result<T, ThemeError>;

static OLD_WNDPROC: OnceCell<WNDPROC> = OnceCell::new();
static LAST_THEME_CHANGE: Mutex<Option<Instant>> = Mutex::new(None);
static TX_THEME: OnceCell<OptionalSender<String>> = OnceCell::new();

pub fn init_theme(hwnd: *mut std::ffi::c_void, tx: OptionalSender<String>) {
    TX_THEME.set(tx).ok();
    let hwnd = HWND(hwnd);
    unsafe {
        let old_proc = SetWindowLongPtrW(hwnd, GWLP_WNDPROC, (sub_wnd_proc as usize).cast_signed());
        OLD_WNDPROC
            .set(std::mem::transmute::<isize, WNDPROC>(old_proc))
            .ok();
    }
}

pub fn get_accent_color() -> ThemeResult<String> {
    let key = CURRENT_USER
        .open(r"Software\Microsoft\Windows\DWM")
        .map_err(|e| ThemeError::OpenKey {
            message: e.to_string(),
        })?;
    let color = key
        .get_u32("AccentColor")
        .map_err(|e| ThemeError::GetValue {
            message: e.to_string(),
        })?;

    let b = (color >> 16) & 0xFF;
    let g = (color >> 8) & 0xFF;
    let r = color & 0xFF;
    Ok(format!("#{r:02x}{g:02x}{b:02x}"))
}

async fn handle_theme_change() {
    {
        let Ok(mut last_change) = LAST_THEME_CHANGE.lock() else {
            return;
        };
        if let Some(last) = *last_change
            && last.elapsed() <= Duration::from_millis(500)
        {
            return;
        }
        *last_change = Some(Instant::now());
    }

    if let (Some(tx), Ok(color)) = (TX_THEME.get(), get_accent_color()) {
        tx.send(color).await.ok();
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
            tokio::spawn(handle_theme_change());
        }
    }

    let old_proc = OLD_WNDPROC.get().copied().unwrap_or_default();
    unsafe { CallWindowProcW(old_proc, hwnd, msg, wparam, lparam) }
}
