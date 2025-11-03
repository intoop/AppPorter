use windows_registry::CURRENT_USER;

use crate::prelude::*;

#[command(async)]
#[specta]
pub(crate) fn set_startup() -> Result<()> {
    let shell_key = CURRENT_USER.create(r"Software\Microsoft\Windows\CurrentVersion\Run")?;
    shell_key.set_string(
        "AppPorter",
        format!(
            "\"{}\" --silent",
            std::env::current_exe()?
                .to_str()
                .ok_or(err!("Failed to get current exe path"))?
        ),
    )?;
    Ok(())
}

#[command(async)]
#[specta]
pub(crate) fn remove_startup() -> Result<()> {
    let shell_key = CURRENT_USER.create(r"Software\Microsoft\Windows\CurrentVersion\Run")?;
    shell_key.remove_value("AppPorter")?;
    Ok(())
}

pub(crate) fn check_and_fix_startup() -> Result<bool> {
    let current_exe = std::env::current_exe()?;
    let app_path = current_exe
        .to_str()
        .ok_or(err!("Failed to get current exe path"))?;
    let expected_value = format!("\"{app_path}\" --silent");

    if let Ok(shell_key) = CURRENT_USER.open(r"Software\Microsoft\Windows\CurrentVersion\Run")
        && let Ok(current_value) = shell_key.get_string("AppPorter")
    {
        if current_value != expected_value {
            set_startup()?;
        }
        return Ok(true);
    }

    Ok(false)
}
