use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::Value;
use systemicons::get_icon;
use tokio::process::Command;

use crate::prelude::*;

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub struct ExeDetails {
    pub product_name: String,
    pub version: String,
    pub copyright: String,
    pub icon_data_url: String,
}

pub async fn get(file_path: String) -> Result<ExeDetails> {
    let file = Path::new(&file_path);

    if !file.exists() {
        anyhow::bail!("File not found: {}", file.display());
    }

    let raw_icon =
        get_icon(&file_path, 64).map_err(|e| anyhow::anyhow!("Failed to extract icon: {e:?}"))?;
    let icon_data_url = format!("data:image/png;base64,{}", STANDARD.encode(&raw_icon));

    let safe_path_for_ps = file_path.replace('\'', "''");
    let ps_command = format!(
        r"[Console]::OutputEncoding = [System.Text.Encoding]::UTF8;
        $ErrorActionPreference = 'Stop';
        try {{
            $file_path = '{safe_path_for_ps}';
            $version_info = (Get-Item $file_path).VersionInfo;
            Write-Output (ConvertTo-Json -Compress @{{
                product_name = $version_info.ProductName;
                file_description = $version_info.FileDescription;
                original_filename = $version_info.OriginalFilename;
                product_version = $version_info.ProductVersion;
                file_version = $version_info.FileVersion;
                copyright = $version_info.LegalCopyright;
                filename = [System.IO.Path]::GetFileNameWithoutExtension($file_path);
            }})
        }} catch {{
            Write-Output (ConvertTo-Json -Compress @{{
                error = $_.Exception.Message;
            }})
        }}"
    );

    let output2 = Command::new("powershell")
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

    if !output2.status.success() {
        anyhow::bail!(
            "PowerShell returned error: {}",
            String::from_utf8_lossy(&output2.stderr)
        );
    }

    let output_str = String::from_utf8_lossy(&output2.stdout);
    let details: Value =
        serde_json::from_str(&output_str).context("Failed to parse version metadata")?;

    let product_name = get_valid_str(&details["product_name"])
        .or_else(|| get_valid_str(&details["file_description"]))
        .or_else(|| {
            get_valid_str(&details["original_filename"]).map(|s| s.trim_end_matches(".exe"))
        })
        .or_else(|| get_valid_str(&details["filename"]))
        .unwrap_or_default();

    let version = get_valid_str(&details["product_version"])
        .or_else(|| get_valid_str(&details["file_version"]))
        .unwrap_or_default();

    let copyright = get_valid_str(&details["copyright"]).unwrap_or_default();

    Ok(ExeDetails {
        product_name: product_name.to_owned(),
        version: version.to_owned(),
        copyright: copyright.to_owned(),
        icon_data_url,
    })
}

fn get_valid_str(value: &Value) -> Option<&str> {
    value
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .map(str::trim)
}
