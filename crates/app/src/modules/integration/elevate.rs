use appporter_utils::system_info::Env;
use tokio::process::Command;

use crate::prelude::*;

pub async fn elevate(revert: bool) -> Result<()> {
    let env = Env::read().await.context("Failed to read environment")?;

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
        std::env::current_exe()
            .context("Failed to get current exe path")?
            .to_string_lossy(),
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
        .await
        .context("Failed to execute PowerShell command")?;

    if !output.status.success() {
        anyhow::bail!(
            "PowerShell command failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    Ok(())
}

pub fn check_run_as_admin(user_sid: &str) -> Result<bool> {
    let registry_path =
        format!(r"{user_sid}\Software\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Layers");
    let exe_path = std::env::current_exe()
        .context("Failed to get current exe path")?
        .to_string_lossy()
        .to_string();

    Ok(windows_registry::USERS
        .open(registry_path)
        .map_err(|e| anyhow!("Failed to open registry key: {e}"))?
        .get_string(exe_path)
        .is_ok_and(|value| value.contains("RUNASADMIN")))
}
