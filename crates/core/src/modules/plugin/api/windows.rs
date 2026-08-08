#![allow(clippy::needless_pass_by_value)]

use crate::{plugin::api::define_api, prelude::*};
use appporter_utils::config_file::ConfigFile as _;

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HttpFetchResult {
    pub(crate) status: u16,
    pub(crate) headers: std::collections::HashMap<String, String>,
    pub(crate) body: String,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HttpHeadResult {
    pub(crate) status: u16,
    pub(crate) content_length: Option<u64>,
    pub(crate) etag: Option<String>,
    pub(crate) final_url: String,
}

#[derive(Debug, Clone, Copy, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FileStat {
    pub(crate) size: u64,
    pub(crate) is_dir: bool,
    pub(crate) is_file: bool,
    pub(crate) is_symlink: bool,
    pub(crate) readonly: bool,
    pub(crate) modified_ms: Option<u64>,
    pub(crate) created_ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DirEntryInfo {
    pub(crate) name: String,
    pub(crate) path: String,
    pub(crate) is_dir: bool,
    pub(crate) is_file: bool,
}

#[derive(Debug, Clone, Copy, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DiskSpaceInfo {
    pub(crate) total: u64,
    pub(crate) available: u64,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PeInfo {
    pub(crate) arch: String,
    pub(crate) is_64: bool,
    pub(crate) is_dll: bool,
    pub(crate) subsystem: Option<u16>,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MsiInfo {
    pub(crate) title: Option<String>,
    pub(crate) author: Option<String>,
    pub(crate) subject: Option<String>,
    pub(crate) comments: Option<String>,
    pub(crate) properties: std::collections::HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LnkInfo {
    pub(crate) target: Option<String>,
    pub(crate) name: Option<String>,
    pub(crate) working_dir: Option<String>,
    pub(crate) arguments: Option<String>,
    pub(crate) icon_location: Option<String>,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RegistryList {
    pub(crate) keys: Vec<String>,
    pub(crate) values: Vec<String>,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct InstalledProgram {
    pub(crate) registry_key: String,
    pub(crate) display_name: String,
    pub(crate) display_version: Option<String>,
    pub(crate) publisher: Option<String>,
    pub(crate) install_location: Option<String>,
    pub(crate) uninstall_string: Option<String>,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct OsInfo {
    pub(crate) name: Option<String>,
    pub(crate) version: Option<String>,
    pub(crate) build: Option<String>,
    pub(crate) long_version: Option<String>,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EnvPathInfo {
    pub(crate) user: Vec<String>,
    pub(crate) system: Vec<String>,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProcessEntry {
    pub(crate) pid: u32,
    pub(crate) name: String,
    pub(crate) exe: Option<String>,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SemverInfo {
    pub(crate) major: u64,
    pub(crate) minor: u64,
    pub(crate) patch: u64,
    pub(crate) pre: Option<String>,
    pub(crate) build: Option<String>,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ChecksumEntry {
    pub(crate) hash: String,
    pub(crate) filename: String,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExecResult {
    pub(crate) exit_code: Option<i32>,
    pub(crate) stdout: String,
    pub(crate) stderr: String,
}

define_api!(
    pub(crate) mod api {
        use super::*;
        use base64::Engine as _;
        use tokio::io::AsyncReadExt as _;

        #[specta::specta]
        pub(crate) async fn get_preferences()
        -> std::result::Result<crate::preferences::Preferences, String> {
            crate::preferences::Preferences::read()
                .await
                .map_err(|e| e.to_string())
        }

        #[specta::specta]
        pub(crate) async fn get_file_metadata(
            path: String,
        ) -> std::result::Result<appporter_utils::windows::file_metadata::ExeDetails, String>
        {
            appporter_utils::windows::file_metadata::get(&path)
                .await
                .map_err(|e| e.to_string())
        }

        #[specta::specta]
        pub(crate) async fn extract_file(
            archive_path: String,
            selected_path: String,
            password: Option<String>,
        ) -> std::result::Result<String, String> {
            let target_path = Path::new("");

            appporter_utils::windows::archive::extract_file(
                Path::new(&archive_path),
                &selected_path,
                target_path,
                password.as_deref(),
            )
            .await
            .map_err(|e| e.to_string())?
            .commit()
            .await
            .map_err(|e| e.to_string())?;

            Ok(target_path.to_owned().to_string_lossy().into_owned())
        }

        #[specta::specta]
        pub(crate) fn join_paths(
            path1: String,
            path2: String,
        ) -> std::result::Result<String, String> {
            if path1.is_empty() {
                return Err("path1 cannot be empty".to_owned());
            }

            if path2.is_empty() {
                return Err("path2 cannot be empty".to_owned());
            }

            Ok(Path::new(&path1).join(path2).to_string_lossy().into_owned())
        }

        #[specta::specta]
        pub(crate) async fn http_fetch(
            url: String,
        ) -> std::result::Result<HttpFetchResult, String> {
            let mut response = reqwest::Client::new()
                .get(&url)
                .send()
                .await
                .map_err(|e| e.to_string())?;

            let status = response.status().as_u16();
            let headers = response
                .headers()
                .iter()
                .map(|(name, value)| {
                    (
                        name.as_str().to_owned(),
                        String::from_utf8_lossy(value.as_bytes()).into_owned(),
                    )
                })
                .collect();

            if response
                .content_length()
                .is_some_and(|length| length > 10 * 1024 * 1024)
            {
                return Err("response body exceeds 10MB limit".to_owned());
            }

            let mut body = Vec::new();
            while let Some(chunk) = response.chunk().await.map_err(|e| e.to_string())? {
                body.extend_from_slice(&chunk);
                if body.len() > 10 * 1024 * 1024 {
                    return Err("response body exceeds 10MB limit".to_owned());
                }
            }

            Ok(HttpFetchResult {
                status,
                headers,
                body: String::from_utf8_lossy(&body).into_owned(),
            })
        }

        #[specta::specta]
        pub(crate) async fn http_head(url: String) -> std::result::Result<HttpHeadResult, String> {
            let response = reqwest::Client::new()
                .head(&url)
                .send()
                .await
                .map_err(|e| e.to_string())?;

            Ok(HttpHeadResult {
                status: response.status().as_u16(),
                content_length: response.content_length(),
                etag: response
                    .headers()
                    .get("etag")
                    .and_then(|value| value.to_str().ok())
                    .map(str::to_owned),
                final_url: response.url().to_string(),
            })
        }

        #[specta::specta]
        pub(crate) async fn fs_exists(path: String) -> std::result::Result<bool, String> {
            tokio::fs::try_exists(&path)
                .await
                .map_err(|e| e.to_string())
        }

        #[specta::specta]
        pub(crate) async fn fs_stat(path: String) -> std::result::Result<FileStat, String> {
            let metadata = tokio::fs::metadata(&path)
                .await
                .map_err(|e| e.to_string())?;

            let to_ms = |time: std::io::Result<std::time::SystemTime>| {
                time.ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
            };

            Ok(FileStat {
                size: metadata.len(),
                is_dir: metadata.is_dir(),
                is_file: metadata.is_file(),
                is_symlink: metadata.file_type().is_symlink(),
                readonly: metadata.permissions().readonly(),
                modified_ms: to_ms(metadata.modified()),
                created_ms: to_ms(metadata.created()),
            })
        }

        #[specta::specta]
        pub(crate) async fn fs_read_dir(
            path: String,
        ) -> std::result::Result<Vec<DirEntryInfo>, String> {
            let mut dir = tokio::fs::read_dir(&path)
                .await
                .map_err(|e| e.to_string())?;
            let mut entries = Vec::new();

            while let Some(entry) = dir.next_entry().await.map_err(|e| e.to_string())? {
                let file_type = entry.file_type().await.ok();
                entries.push(DirEntryInfo {
                    name: entry.file_name().to_string_lossy().into_owned(),
                    path: entry.path().to_string_lossy().into_owned(),
                    is_dir: file_type.as_ref().is_some_and(std::fs::FileType::is_dir),
                    is_file: file_type.as_ref().is_some_and(std::fs::FileType::is_file),
                });
            }

            Ok(entries)
        }

        #[specta::specta]
        pub(crate) async fn fs_glob(pattern: String) -> std::result::Result<Vec<String>, String> {
            tokio::task::spawn_blocking(move || {
                glob::glob(&pattern)
                    .map_err(|e| e.to_string())
                    .map(|paths| {
                        paths
                            .filter_map(std::result::Result::ok)
                            .map(|path| path.to_string_lossy().into_owned())
                            .collect()
                    })
            })
            .await
            .map_err(|e| e.to_string())?
        }

        #[specta::specta]
        pub(crate) async fn fs_read_text(
            path: String,
            encoding: Option<String>,
        ) -> std::result::Result<String, String> {
            let bytes = tokio::fs::read(&path).await.map_err(|e| e.to_string())?;

            match encoding {
                Some(label) => {
                    let encoding = encoding_rs::Encoding::for_label(label.as_bytes())
                        .ok_or_else(|| format!("unknown encoding: {label}"))?;
                    Ok(encoding.decode(&bytes).0.into_owned())
                }
                None => Ok(String::from_utf8_lossy(&bytes).into_owned()),
            }
        }

        #[specta::specta]
        pub(crate) async fn fs_read_binary(
            path: String,
            max_size: u32,
        ) -> std::result::Result<Vec<u8>, String> {
            let metadata = tokio::fs::metadata(&path)
                .await
                .map_err(|e| e.to_string())?;

            if metadata.len() > u64::from(max_size) {
                return Err(format!(
                    "file size {} exceeds limit {max_size}",
                    metadata.len()
                ));
            }

            tokio::fs::read(&path).await.map_err(|e| e.to_string())
        }

        #[specta::specta]
        pub(crate) fn fs_disk_space(path: String) -> std::result::Result<DiskSpaceInfo, String> {
            let disks = sysinfo::Disks::new_with_refreshed_list();
            let target = Path::new(&path);

            let disk = disks
                .iter()
                .filter(|disk| target.starts_with(disk.mount_point()))
                .max_by_key(|disk| disk.mount_point().as_os_str().len())
                .ok_or_else(|| format!("no disk found for path: {path}"))?;

            Ok(DiskSpaceInfo {
                total: disk.total_space(),
                available: disk.available_space(),
            })
        }

        #[specta::specta]
        pub(crate) async fn fs_hash(
            path: String,
            algo: String,
        ) -> std::result::Result<String, String> {
            use md5::Digest as _;

            let mut file = tokio::fs::File::open(&path)
                .await
                .map_err(|e| e.to_string())?;
            let mut buffer = vec![0_u8; 64 * 1024];

            macro_rules! digest_hash {
                ($hasher:expr) => {{
                    let mut hasher = $hasher;
                    loop {
                        let read = file.read(&mut buffer).await.map_err(|e| e.to_string())?;
                        if read == 0 {
                            break;
                        }
                        hasher.update(&buffer[..read]);
                    }
                    hex::encode(hasher.finalize())
                }};
            }

            match algo.as_str() {
                "sha256" => Ok(digest_hash!(sha2::Sha256::new())),
                "sha1" => Ok(digest_hash!(sha1::Sha1::new())),
                "md5" => Ok(digest_hash!(md5::Md5::new())),
                "blake3" => {
                    let mut hasher = blake3::Hasher::new();
                    loop {
                        let read = file.read(&mut buffer).await.map_err(|e| e.to_string())?;
                        if read == 0 {
                            break;
                        }
                        hasher.update(&buffer[..read]);
                    }
                    Ok(hasher.finalize().to_hex().to_string())
                }
                _ => Err(format!("unsupported hash algorithm: {algo}")),
            }
        }

        #[specta::specta]
        pub(crate) fn fs_find_executable(name: String) -> Option<String> {
            which::which(&name)
                .ok()
                .map(|path| path.to_string_lossy().into_owned())
        }

        #[specta::specta]
        pub(crate) fn path_join(parts: Vec<String>) -> String {
            let mut joined = PathBuf::new();
            for part in parts {
                joined.push(part);
            }
            joined.to_string_lossy().into_owned()
        }

        #[specta::specta]
        pub(crate) fn path_normalize(path: String) -> String {
            path_clean::clean(&path).to_string_lossy().into_owned()
        }

        #[specta::specta]
        pub(crate) fn path_basename(path: String) -> String {
            Path::new(&path)
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default()
        }

        #[specta::specta]
        pub(crate) fn path_dirname(path: String) -> String {
            Path::new(&path)
                .parent()
                .map(|parent| parent.to_string_lossy().into_owned())
                .unwrap_or_default()
        }

        #[specta::specta]
        pub(crate) fn path_extname(path: String) -> String {
            Path::new(&path)
                .extension()
                .map(|extension| extension.to_string_lossy().into_owned())
                .unwrap_or_default()
        }

        #[specta::specta]
        pub(crate) fn path_known(id: String) -> std::result::Result<String, String> {
            let path = match id.as_str() {
                "programFiles" => std::env::var("ProgramFiles").ok().map(PathBuf::from),
                "programFilesX86" => std::env::var("ProgramFiles(x86)").ok().map(PathBuf::from),
                "localAppData" => dirs::data_local_dir(),
                "roamingAppData" => dirs::config_dir(),
                "home" => dirs::home_dir(),
                "desktop" => dirs::desktop_dir(),
                "documents" => dirs::document_dir(),
                "downloads" => dirs::download_dir(),
                "startMenu" => {
                    dirs::config_dir().map(|dir| dir.join(r"Microsoft\Windows\Start Menu"))
                }
                "startup" => dirs::config_dir()
                    .map(|dir| dir.join(r"Microsoft\Windows\Start Menu\Programs\Startup")),
                "fonts" => std::env::var("windir")
                    .ok()
                    .map(|windir| PathBuf::from(windir).join("Fonts")),
                "temp" => Some(std::env::temp_dir()),
                _ => return Err(format!("unknown known-path id: {id}")),
            };

            path.map(|path| path.to_string_lossy().into_owned())
                .ok_or_else(|| format!("known path unavailable: {id}"))
        }

        #[specta::specta]
        pub(crate) async fn archive_list(path: String) -> std::result::Result<Vec<String>, String> {
            let path_7z = appporter_utils::windows::archive::get_7z_path()
                .await
                .map_err(|e| e.to_string())?;

            let output = tokio::process::Command::new(path_7z)
                .args(["l", path.as_str(), "-y"])
                .creation_flags(0x0800_0000)
                .output()
                .await
                .map_err(|e| e.to_string())?;

            if !output.status.success() {
                return Err(String::from_utf8_lossy(&output.stderr).into_owned());
            }

            Ok(appporter_utils::windows::archive::parse_7z_output(
                &String::from_utf8_lossy(&output.stdout),
            ))
        }

        #[specta::specta]
        pub(crate) async fn archive_read_entry(
            path: String,
            entry: String,
            max_size: u32,
        ) -> std::result::Result<Vec<u8>, String> {
            let target = std::env::temp_dir().join(format!("appporter-entry-{}", Uuid::new_v4()));

            appporter_utils::windows::archive::extract_file(Path::new(&path), &entry, &target, None)
                .await
                .map_err(|e| e.to_string())?
                .commit()
                .await
                .map_err(|e| e.to_string())?;

            let metadata = tokio::fs::metadata(&target)
                .await
                .map_err(|e| e.to_string())?;

            if metadata.len() > u64::from(max_size) {
                let _ = tokio::fs::remove_file(&target).await;
                return Err(format!(
                    "entry size {} exceeds limit {max_size}",
                    metadata.len()
                ));
            }

            let bytes = tokio::fs::read(&target).await.map_err(|e| e.to_string())?;
            let _ = tokio::fs::remove_file(&target).await;

            Ok(bytes)
        }

        #[specta::specta]
        pub(crate) async fn binary_pe_info(path: String) -> std::result::Result<PeInfo, String> {
            let bytes = tokio::fs::read(&path).await.map_err(|e| e.to_string())?;
            let pe = goblin::pe::PE::parse(&bytes).map_err(|e| e.to_string())?;

            let arch = match pe.header.coff_header.machine {
                0x014c => "x86".to_owned(),
                0x8664 => "x64".to_owned(),
                0xaa64 => "arm64".to_owned(),
                0x01c0 | 0x01c4 => "arm".to_owned(),
                other => format!("unknown(0x{other:04x})"),
            };

            Ok(PeInfo {
                arch,
                is_64: pe.is_64,
                is_dll: pe.is_lib,
                subsystem: pe
                    .header
                    .optional_header
                    .map(|header| header.windows_fields.subsystem),
            })
        }

        #[specta::specta]
        pub(crate) fn binary_extract_icon(path: String) -> std::result::Result<String, String> {
            let icon = systemicons::get_icon(&path, 64).map_err(|e| format!("{e:?}"))?;
            Ok(base64::engine::general_purpose::STANDARD.encode(icon))
        }

        #[specta::specta]
        pub(crate) async fn binary_msi_info(path: String) -> std::result::Result<MsiInfo, String> {
            tokio::task::spawn_blocking(move || {
                let mut package = msi::open(&path).map_err(|e| e.to_string())?;
                let mut properties = std::collections::HashMap::new();

                if let Ok(rows) = package.select_rows(msi::Select::table("Property")) {
                    for row in rows {
                        if let (Some(name), Some(value)) = (row[0].as_str(), row[1].as_str()) {
                            properties.insert(name.to_owned(), value.to_owned());
                        }
                    }
                }

                let summary = package.summary_info();

                Ok(MsiInfo {
                    title: summary.title().map(str::to_owned),
                    author: summary.author().map(str::to_owned),
                    subject: summary.subject().map(str::to_owned),
                    comments: summary.comments().map(str::to_owned),
                    properties,
                })
            })
            .await
            .map_err(|e| e.to_string())?
        }

        #[specta::specta]
        pub(crate) async fn binary_installer_detect(
            path: String,
        ) -> std::result::Result<String, String> {
            let file = tokio::fs::File::open(&path)
                .await
                .map_err(|e| e.to_string())?;
            let mut buffer = Vec::new();
            let mut reader = file.take(4 * 1024 * 1024);
            reader
                .read_to_end(&mut buffer)
                .await
                .map_err(|e| e.to_string())?;

            if buffer.starts_with(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]) {
                return Ok("msi".to_owned());
            }

            for (needle, kind) in [
                (b"Nullsoft".as_slice(), "nsis"),
                (b"Inno Setup".as_slice(), "inno"),
                (b"Squirrel".as_slice(), "squirrel"),
            ] {
                if buffer.windows(needle.len()).any(|window| window == needle) {
                    return Ok(kind.to_owned());
                }
            }

            Ok("unknown".to_owned())
        }

        #[specta::specta]
        pub(crate) fn binary_lnk_info(path: String) -> std::result::Result<LnkInfo, String> {
            let link = lnk::ShellLink::open(&path, encoding_rs::WINDOWS_1252)
                .map_err(|e| format!("{e:?}"))?;

            let string_data = link.string_data();

            Ok(LnkInfo {
                target: link
                    .link_info()
                    .as_ref()
                    .and_then(|info| info.local_base_path().map(str::to_owned)),
                name: string_data.name_string().clone(),
                working_dir: string_data.working_dir().clone(),
                arguments: string_data.command_line_arguments().clone(),
                icon_location: string_data.icon_location().clone(),
            })
        }

        #[specta::specta]
        pub(crate) fn registry_get(
            key: String,
            value_name: Option<String>,
        ) -> std::result::Result<Option<serde_json::Value>, String> {
            let (root_name, sub_path) = key.split_once('\\').unwrap_or((key.as_str(), ""));
            let root = match root_name {
                "HKLM" | "HKEY_LOCAL_MACHINE" => windows_registry::LOCAL_MACHINE,
                "HKCU" | "HKEY_CURRENT_USER" => windows_registry::CURRENT_USER,
                "HKCR" | "HKEY_CLASSES_ROOT" => windows_registry::CLASSES_ROOT,
                "HKU" | "HKEY_USERS" => windows_registry::USERS,
                "HKCC" | "HKEY_CURRENT_CONFIG" => windows_registry::CURRENT_CONFIG,
                _ => return Err(format!("unknown registry root: {root_name}")),
            };

            let Ok(opened) = root.open(sub_path) else {
                return Ok(None);
            };
            let name = value_name.unwrap_or_default();

            if let Ok(value) = opened.get_string(&name) {
                return Ok(Some(serde_json::Value::from(value)));
            }
            if let Ok(value) = opened.get_multi_string(&name) {
                return Ok(Some(serde_json::Value::from(value)));
            }
            if let Ok(value) = opened.get_u32(&name) {
                return Ok(Some(serde_json::Value::from(value)));
            }
            if let Ok(value) = opened.get_u64(&name) {
                return Ok(Some(serde_json::Value::from(value)));
            }
            if let Ok(value) = opened.get_value(&name) {
                return Ok(Some(serde_json::Value::from(value.to_vec())));
            }

            Ok(None)
        }

        #[specta::specta]
        pub(crate) fn registry_list(key: String) -> std::result::Result<RegistryList, String> {
            let (root_name, sub_path) = key.split_once('\\').unwrap_or((key.as_str(), ""));
            let root = match root_name {
                "HKLM" | "HKEY_LOCAL_MACHINE" => windows_registry::LOCAL_MACHINE,
                "HKCU" | "HKEY_CURRENT_USER" => windows_registry::CURRENT_USER,
                "HKCR" | "HKEY_CLASSES_ROOT" => windows_registry::CLASSES_ROOT,
                "HKU" | "HKEY_USERS" => windows_registry::USERS,
                "HKCC" | "HKEY_CURRENT_CONFIG" => windows_registry::CURRENT_CONFIG,
                _ => return Err(format!("unknown registry root: {root_name}")),
            };

            let opened = root.open(sub_path).map_err(|e| e.to_string())?;

            Ok(RegistryList {
                keys: opened.keys().map_err(|e| e.to_string())?.collect(),
                values: opened
                    .values()
                    .map_err(|e| e.to_string())?
                    .map(|(name, _)| name)
                    .collect(),
            })
        }

        #[specta::specta]
        pub(crate) fn registry_exists(
            key: String,
            value_name: Option<String>,
        ) -> std::result::Result<bool, String> {
            let (root_name, sub_path) = key.split_once('\\').unwrap_or((key.as_str(), ""));
            let root = match root_name {
                "HKLM" | "HKEY_LOCAL_MACHINE" => windows_registry::LOCAL_MACHINE,
                "HKCU" | "HKEY_CURRENT_USER" => windows_registry::CURRENT_USER,
                "HKCR" | "HKEY_CLASSES_ROOT" => windows_registry::CLASSES_ROOT,
                "HKU" | "HKEY_USERS" => windows_registry::USERS,
                "HKCC" | "HKEY_CURRENT_CONFIG" => windows_registry::CURRENT_CONFIG,
                _ => return Err(format!("unknown registry root: {root_name}")),
            };

            let Ok(opened) = root.open(sub_path) else {
                return Ok(false);
            };

            match value_name {
                Some(name) => Ok(opened.get_value(&name).is_ok()),
                None => Ok(true),
            }
        }

        #[specta::specta]
        pub(crate) fn registry_installed_programs() -> Vec<InstalledProgram> {
            let roots = [
                (
                    windows_registry::LOCAL_MACHINE,
                    r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
                ),
                (
                    windows_registry::LOCAL_MACHINE,
                    r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
                ),
                (
                    windows_registry::CURRENT_USER,
                    r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
                ),
            ];

            let mut programs = Vec::new();
            for (root, base) in roots {
                let Ok(key) = root.open(base) else { continue };
                let Ok(subkeys) = key.keys() else { continue };

                for name in subkeys {
                    let Ok(sub) = key.open(&name) else { continue };
                    let Some(display_name) =
                        sub.get_string("DisplayName").ok().filter(|s| !s.is_empty())
                    else {
                        continue;
                    };

                    programs.push(InstalledProgram {
                        registry_key: name,
                        display_name,
                        display_version: sub.get_string("DisplayVersion").ok(),
                        publisher: sub.get_string("Publisher").ok(),
                        install_location: sub.get_string("InstallLocation").ok(),
                        uninstall_string: sub.get_string("UninstallString").ok(),
                    });
                }
            }

            programs
        }

        #[specta::specta]
        pub(crate) fn sys_os() -> OsInfo {
            OsInfo {
                name: sysinfo::System::name(),
                version: sysinfo::System::os_version(),
                build: sysinfo::System::kernel_version(),
                long_version: sysinfo::System::long_os_version(),
            }
        }

        #[specta::specta]
        pub(crate) fn sys_arch() -> String {
            std::env::consts::ARCH.to_owned()
        }

        #[specta::specta]
        pub(crate) fn sys_locale() -> Option<String> {
            sys_locale::get_locale()
        }

        #[specta::specta]
        pub(crate) fn sys_is_elevated() -> std::result::Result<bool, String> {
            check_elevation::is_elevated().map_err(|e| e.to_string())
        }

        #[specta::specta]
        pub(crate) fn sys_env(name: String) -> Option<String> {
            std::env::var(name).ok()
        }

        #[specta::specta]
        pub(crate) fn sys_env_path() -> EnvPathInfo {
            let mut user = Vec::new();
            let mut system = Vec::new();

            if let Ok(key) = windows_registry::CURRENT_USER.open("Environment")
                && let Ok(value) = key.get_string("Path")
            {
                user = value
                    .split(';')
                    .filter(|entry| !entry.is_empty())
                    .map(str::to_owned)
                    .collect();
            }

            if let Ok(key) = windows_registry::LOCAL_MACHINE
                .open(r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment")
                && let Ok(value) = key.get_string("Path")
            {
                system = value
                    .split(';')
                    .filter(|entry| !entry.is_empty())
                    .map(str::to_owned)
                    .collect();
            }

            EnvPathInfo { user, system }
        }

        #[specta::specta]
        pub(crate) fn sys_process_list(filter: Option<String>) -> Vec<ProcessEntry> {
            let mut system = sysinfo::System::new();
            system.refresh_processes(sysinfo::ProcessesToUpdate::All, true);

            let filter = filter.map(|f| f.to_lowercase());

            system
                .processes()
                .iter()
                .filter_map(|(pid, process)| {
                    let name = process.name().to_string_lossy().into_owned();
                    if let Some(filter) = &filter
                        && !name.to_lowercase().contains(filter)
                    {
                        return None;
                    }
                    Some(ProcessEntry {
                        pid: pid.as_u32(),
                        name,
                        exe: process
                            .exe()
                            .map(|path| path.to_string_lossy().into_owned()),
                    })
                })
                .collect()
        }

        #[specta::specta]
        pub(crate) fn sys_is_file_locked(path: String) -> bool {
            if !Path::new(&path).is_file() {
                return false;
            }

            match std::fs::OpenOptions::new().write(true).open(&path) {
                Ok(_) => false,
                Err(e) => matches!(e.raw_os_error(), Some(32 | 33)),
            }
        }

        #[specta::specta]
        pub(crate) fn parse_toml(text: String) -> std::result::Result<serde_json::Value, String> {
            toml::from_str(&text).map_err(|e| e.to_string())
        }

        #[specta::specta]
        pub(crate) fn parse_yaml(text: String) -> std::result::Result<serde_json::Value, String> {
            serde_yaml_ng::from_str(&text).map_err(|e| e.to_string())
        }

        #[specta::specta]
        pub(crate) fn parse_ini(text: String) -> std::result::Result<serde_json::Value, String> {
            let parsed = ini::Ini::load_from_str(&text).map_err(|e| e.to_string())?;

            let mut root = serde_json::Map::new();
            for (section, properties) in &parsed {
                let mut object = serde_json::Map::new();
                for (name, value) in properties {
                    object.insert(name.to_owned(), serde_json::Value::from(value));
                }
                root.insert(
                    section.unwrap_or_default().to_owned(),
                    serde_json::Value::Object(object),
                );
            }

            Ok(serde_json::Value::Object(root))
        }

        #[specta::specta]
        pub(crate) fn parse_xml(text: String) -> std::result::Result<serde_json::Value, String> {
            quick_xml::de::from_str(&text).map_err(|e| e.to_string())
        }

        #[specta::specta]
        pub(crate) fn parse_vdf(text: String) -> std::result::Result<serde_json::Value, String> {
            keyvalues_serde::from_str(&text).map_err(|e| e.to_string())
        }

        #[specta::specta]
        pub(crate) fn parse_semver(version: String) -> std::result::Result<SemverInfo, String> {
            let parsed = semver::Version::parse(version.trim().trim_start_matches('v'))
                .map_err(|e| e.to_string())?;

            Ok(SemverInfo {
                major: parsed.major,
                minor: parsed.minor,
                patch: parsed.patch,
                pre: (!parsed.pre.is_empty()).then(|| parsed.pre.as_str().to_owned()),
                build: (!parsed.build.is_empty()).then(|| parsed.build.as_str().to_owned()),
            })
        }

        #[specta::specta]
        pub(crate) fn parse_compare_versions(
            a: String,
            b: String,
        ) -> std::result::Result<i32, String> {
            match version_compare::compare(&a, &b) {
                Ok(version_compare::Cmp::Lt) => Ok(-1),
                Ok(version_compare::Cmp::Gt) => Ok(1),
                Ok(_) => Ok(0),
                Err(()) => Err(format!("cannot compare versions: {a} vs {b}")),
            }
        }

        #[specta::specta]
        pub(crate) fn parse_checksum_file(text: String) -> Vec<ChecksumEntry> {
            text.lines()
                .filter_map(|line| {
                    let line = line.trim();
                    if line.is_empty() || line.starts_with('#') {
                        return None;
                    }
                    let (hash, rest) = line.split_once(char::is_whitespace)?;
                    Some(ChecksumEntry {
                        hash: hash.to_owned(),
                        filename: rest.trim().trim_start_matches('*').to_owned(),
                    })
                })
                .collect()
        }

        #[specta::specta]
        pub(crate) async fn exec_run(
            cmd: String,
            args: Vec<String>,
            timeout_ms: Option<u32>,
        ) -> std::result::Result<ExecResult, String> {
            let timeout = std::time::Duration::from_millis(u64::from(timeout_ms.unwrap_or(60_000)));

            let output = tokio::time::timeout(
                timeout,
                tokio::process::Command::new(&cmd)
                    .args(&args)
                    .creation_flags(0x0800_0000)
                    .output(),
            )
            .await
            .map_err(|_| format!("command timed out: {cmd}"))?
            .map_err(|e| e.to_string())?;

            Ok(ExecResult {
                exit_code: output.status.code(),
                stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
                stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
            })
        }
    }
);
