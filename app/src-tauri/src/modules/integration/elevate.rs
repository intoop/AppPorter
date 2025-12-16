use app_porter_utils::env::Env;
use tokio::process::Command;

use crate::prelude::*;

#[command(async)]
#[specta]
pub(crate) async fn elevate(revert: bool) -> Result<()> {
    let env = Env::read().await?;

    let operation = if revert {
        "Remove-ItemProperty -Path $regPath -Name $programPath -ErrorAction SilentlyContinue"
    } else {
        "Set-ItemProperty -Path $regPath -Name $programPath -Value $adminFlag"
    };

    let ps_command = format!(
        r#"
        $programPath = "{}"
        $regPath = "Registry::HKEY_USERS\{}\Software\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Layers"
        $adminFlag = "~ RUNASADMIN"
        {}
        "#,
        std::env::current_exe()?.to_string_lossy(),
        env.user_sid,
        operation
    );

    let output = Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            &ps_command,
        ])
        .creation_flags(0x0800_0000)
        .output()
        .await?;

    if !output.status.success() {
        return Err(err!("{}", String::from_utf8_lossy(&output.stderr)));
    }
    Ok(())
}

pub(crate) fn check_run_as_admin(user_sid: &str) -> Result<bool> {
    let registry_path =
        format!(r"{user_sid}\Software\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Layers");
    let exe_path = std::env::current_exe()?.to_string_lossy().to_string();

    Ok(windows_registry::USERS
        .open(registry_path)?
        .get_string(exe_path)
        .is_ok_and(|value| value.contains("RUNASADMIN")))
}
