use crate::prelude::*;
use std::time::Duration;
use tokio::sync::watch;
use windows_registry::CURRENT_USER;

pub fn init_theme(tx: watch::Sender<String>) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(1));

        loop {
            interval.tick().await;

            if let Ok(color) = get_accent_color() {
                tx.send_if_modified(|current| {
                    if *current == color {
                        false
                    } else {
                        *current = color;
                        true
                    }
                });
            }
        }
    });
}

#[tracing::instrument]
pub fn get_accent_color() -> Result<String> {
    let key = CURRENT_USER
        .open(r"Software\Microsoft\Windows\DWM")
        .code(Error::Unknown)?;
    let color = key.get_u32("AccentColor").code(Error::Unknown)?;

    let b = (color >> 16) & 0xFF;
    let g = (color >> 8) & 0xFF;
    let r = color & 0xFF;
    Ok(format!("#{r:02x}{g:02x}{b:02x}"))
}
