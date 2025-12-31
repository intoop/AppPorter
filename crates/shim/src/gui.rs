#![windows_subsystem = "windows"]

use std::process::exit;

use appporter_shim::shim;
use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};

fn show_error_dialog(message: &str) {
    let msg = shim::to_wide_null(message);
    let title = shim::to_wide_null("AppPorter Shim Error");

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
    match shim::run() {
        Ok(code) => exit(code),
        Err(e) => {
            show_error_dialog(&e);
            exit(1);
        }
    }
}
