use crate::prelude::*;
use tokio::process::Command;
use appporter_utils::windows::system_info::get_user_sid;

#[tracing::instrument(err)]
pub async fn elevate(revert: bool) -> Result<()> {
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
        std::env::current_exe().unknown()?.to_string_lossy(),
        get_user_sid().await.unknown()?,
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
        .unknown()?;

    if !output.status.success() {
        return Err(Error::from_error(
            Error::PowerShellCommandFailed,
            String::from_utf8_lossy(&output.stderr).into_owned(),
        ));
    }
    Ok(())
}

#[tracing::instrument(skip(user_sid), err)]
pub fn check_run_as_admin(user_sid: &str) -> Result<bool> {
    let registry_path =
        format!(r"{user_sid}\Software\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Layers");
    let exe_path = std::env::current_exe()
        .unknown()?
        .to_string_lossy()
        .into_owned();

    Ok(windows_registry::USERS
        .open(registry_path)
        .unknown()?
        .get_string(exe_path)
        .is_ok_and(|value| value.contains("RUNASADMIN")))
}
