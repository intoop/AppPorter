use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::Value;
use systemicons::get_icon;
use tokio::process::Command;

use crate::{pe, prelude::*, types::ExecutableType};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub struct ExeDetails {
    pub name: String,
    pub version: String,
    pub publisher: String,
    pub icon: String,
    pub executable_type: ExecutableType,
}

pub async fn get(file_path: &str) -> Result<ExeDetails> {
    let file = Path::new(&file_path);

    if !file.exists() {
        anyhow::bail!("File not found: {}", file.display());
    }

    let raw_icon =
        get_icon(file_path, 64).map_err(|e| anyhow::anyhow!("Failed to extract icon: {e:?}"))?;
    let icon = format!("data:image/png;base64,{}", STANDARD.encode(&raw_icon));

    let safe_path_for_ps = file_path.replace('\'', "''");
    let ps_command = format!(
        r"[Console]::OutputEncoding = [System.Text.Encoding]::UTF8;
        $ErrorActionPreference = 'Stop';
        try {{
            $file_path = '{safe_path_for_ps}';
            $version_info = (Get-Item $file_path).VersionInfo;
            Write-Output (ConvertTo-Json -Compress @{{
                name = $version_info.ProductName;
                file_description = $version_info.FileDescription;
                original_filename = $version_info.OriginalFilename;
                product_version = $version_info.ProductVersion;
                file_version = $version_info.FileVersion;
                publisher = $version_info.LegalCopyright;
                filename = [System.IO.Path]::GetFileNameWithoutExtension($file_path);
            }})
        }} catch {{
            Write-Output (ConvertTo-Json -Compress @{{
                error = $_.Exception.Message;
            }})
        }}"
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
        .context("PowerShell execution failed")?;

    if !output.status.success() {
        anyhow::bail!(
            "PowerShell returned error: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    let output_str = String::from_utf8_lossy(&output.stdout);
    let details: Value =
        serde_json::from_str(&output_str).context("Failed to parse version metadata")?;

    let name = get_valid_str(&details["name"])
        .or_else(|| get_valid_str(&details["file_description"]))
        .or_else(|| {
            get_valid_str(&details["original_filename"]).map(|s| s.trim_end_matches(".exe"))
        })
        .or_else(|| get_valid_str(&details["filename"]))
        .unwrap_or_default();

    let version = get_valid_str(&details["product_version"])
        .or_else(|| get_valid_str(&details["file_version"]))
        .unwrap_or_default();

    let publisher = get_valid_str(&details["publisher"]).unwrap_or_default();

    let executable_type = pe::get_executable_type(Path::new(file_path))
        .await
        .unwrap_or(ExecutableType::Gui);

    Ok(ExeDetails {
        name: name.to_owned(),
        version: version.to_owned(),
        publisher: publisher.to_owned(),
        icon,
        executable_type,
    })
}

fn get_valid_str(value: &Value) -> Option<&str> {
    value
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .map(str::trim)
}
