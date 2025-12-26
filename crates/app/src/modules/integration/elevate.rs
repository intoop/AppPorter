use app_porter_utils::env::Env;
use tokio::process::Command;

use crate::prelude::*;

#[derive(Debug, Error)]
pub enum ElevateError {
    #[error("Failed to read environment")]
    ReadEnv(#[source] app_porter_utils::env::EnvError),
    #[error("Failed to get current exe path")]
    CurrentExe(#[source] std::io::Error),
    #[error("Failed to execute PowerShell command")]
    PowerShell(#[source] std::io::Error),
    #[error("PowerShell command failed: {message}")]
    PowerShellFailed { message: String },
    #[error("Failed to open registry key")]
    OpenRegistry { message: String },
}

pub type ElevateResult<T> = Result<T, ElevateError>;

pub async fn elevate(revert: bool) -> ElevateResult<()> {
    let env = Env::read().await.map_err(ElevateError::ReadEnv)?;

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
            .map_err(ElevateError::CurrentExe)?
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
        .map_err(ElevateError::PowerShell)?;

    if !output.status.success() {
        return Err(ElevateError::PowerShellFailed {
            message: String::from_utf8_lossy(&output.stderr).to_string(),
        });
    }
    Ok(())
}

pub fn check_run_as_admin(user_sid: &str) -> ElevateResult<bool> {
    let registry_path =
        format!(r"{user_sid}\Software\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Layers");
    let exe_path = std::env::current_exe()
        .map_err(ElevateError::CurrentExe)?
        .to_string_lossy()
        .to_string();

    Ok(windows_registry::USERS
        .open(registry_path)
        .map_err(|e| ElevateError::OpenRegistry {
            message: e.to_string(),
        })?
        .get_string(exe_path)
        .is_ok_and(|value| value.contains("RUNASADMIN")))
}
