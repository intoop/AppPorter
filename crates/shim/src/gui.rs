#![windows_subsystem = "windows"]

use std::{ffi::OsStr, os::windows::ffi::OsStrExt as _, process::exit};

use appporter_shim::shim;
use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};

fn to_wide_chars(s: &str) -> Vec<u16> {
    OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

fn show_error_dialog(message: &str) {
    let title = to_wide_chars("PAM Launcher Error");
    let msg = to_wide_chars(message);

    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            msg.as_ptr(),
            title.as_ptr(),
            MB_ICONERROR | MB_OK,
        );
    }
}

fn main() {
    if let Err(e) = shim::run() {
        show_error_dialog(&e);
        exit(1);
    }
}
