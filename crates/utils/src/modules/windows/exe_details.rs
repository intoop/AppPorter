use crate::prelude::*;
use appporter_shared::types::ExecutableType;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::Value;
use systemicons::get_icon;
use tokio::process::Command;

#[derive(Debug, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ExeDetails {
    pub name: String,
    pub version: String,
    pub publisher: String,
    pub icon: String,
    pub executable_type: ExecutableType,
}

#[tracing::instrument(err)]
pub async fn get(file_path: &str) -> Result<ExeDetails> {
    let file = Path::new(&file_path);

    if !file.exists() {
        return Error::FileNotFound.log();
    }

    let raw_icon = get_icon(file_path, 64).code(Error::IconExtractionFailed)?;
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
        .await?;

    if !output.status.success() {
        return Error::fail_with(
            Error::ExternalCommandFailed,
            String::from_utf8_lossy(&output.stderr),
        );
    }

    let output_str = String::from_utf8_lossy(&output.stdout);
    let details: Value = serde_json::from_str(&output_str)?;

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

    let executable_type = get_executable_type(Path::new(file_path))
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

#[tracing::instrument(err)]
async fn get_executable_type(file_path: &Path) -> Result<ExecutableType> {
    let buffer = tokio::fs::read(file_path).await?;

    let pe = goblin::pe::PE::parse(&buffer)?;

    let optional_header = pe
        .header
        .optional_header
        .ok_code(Error::PeOptionalHeaderUnavailable)?;

    let subsystem = optional_header.windows_fields.subsystem;

    match subsystem {
        2 => Ok(ExecutableType::Gui),
        3 => Ok(ExecutableType::Cli),
        _ => Ok(ExecutableType::default()),
    }
}

fn get_valid_str(value: &Value) -> Option<&str> {
    value
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .map(str::trim)
}
