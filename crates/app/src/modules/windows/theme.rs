use crate::prelude::*;
use windows_registry::CURRENT_USER;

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
