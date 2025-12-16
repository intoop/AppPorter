use std::{env, os::windows::process::CommandExt as _, process::Stdio};

use tokio::process::Command;

use crate::prelude::*;

pub async fn get_7z_path() -> Result<PathBuf> {
    let current_exe = env::current_exe().context("Failed to get current exe path")?;
    let current_dir = current_exe
        .parent()
        .ok_or_else(|| err!("Failed to get exe directory"))?;

    let files = vec![
        (
            "7z.dll",
            include_bytes!("../../resources/7z.dll").as_slice(),
        ),
        (
            "7z.exe",
            include_bytes!("../../resources/7z.exe").as_slice(),
        ),
    ];

    for (filename, bytes) in &files {
        let file_path = current_dir.join(filename);
        if !file_path.exists()
            || tokio::fs::metadata(&file_path)
                .await
                .with_context(|| format!("Failed to read metadata for {}", file_path.display()))?
                .len()
                != bytes.len() as u64
        {
            tokio::fs::write(&file_path, bytes)
                .await
                .with_context(|| format!("Failed to write {}", file_path.display()))?;
        }
    }

    Ok(current_dir.join("7z.exe"))
}

#[must_use]
pub fn sanitize_path(path: &str) -> String {
    path.replace('/', "\\")
        .split('\\')
        .filter(|part| !part.is_empty() && *part != "." && *part != ".." && !part.contains(':'))
        .collect::<Vec<_>>()
        .join("\\")
}

pub async fn extract(
    archive_path: &str,
    install_path: &Path,
    tx: &OptionalSender<u32>,
    password: Option<&str>,
) -> Result<()> {
    let path_7z = get_7z_path()
        .await
        .context("Failed to locate 7-Zip binary")?;
    let password_arg = format!("-p{}", password.unwrap_or(""));

    let output = Command::new(&path_7z)
        .args(["l", archive_path, "-y", &password_arg])
        .creation_flags(0x0800_0000)
        .output()
        .await
        .with_context(|| format!("Failed to list archive {archive_path} with 7-Zip"))?;

    if !output.status.success() {
        let error_str = String::from_utf8_lossy(&output.stderr);
        return Err(
            if error_str.contains("Cannot open encrypted archive. Wrong password?") {
                err!("Wrong password")
            } else {
                err!("Failed to list archive contents")
            },
        );
    }

    let paths = parse_7z_output(&String::from_utf8_lossy(&output.stdout));
    let canonical_install_path =
        tokio::fs::canonicalize(install_path)
            .await
            .with_context(|| {
                format!(
                    "Failed to canonicalize install path {}",
                    install_path.display()
                )
            })?;

    for path in &paths {
        let target_path = Path::new(install_path).join(sanitize_path(path));
        if let Ok(canonical_path) =
            tokio::fs::canonicalize(target_path.parent().unwrap_or(Path::new(install_path))).await
            && !canonical_path.starts_with(&canonical_install_path)
        {
            return Err(err!(
                "Security violation: Path traversal detected in archive: {}",
                path
            ));
        }
    }

    let output_dir = format!("-o{}", install_path.to_string_lossy());
    let mut extract_args = vec![
        "-bsp2",
        "x",
        archive_path,
        &output_dir,
        "-y",
        "-aoa",
        "-snl",
    ];

    if password.is_some() {
        extract_args.push(&password_arg);
    }

    let mut child = std::process::Command::new(&path_7z)
        .args(extract_args)
        .creation_flags(0x0800_0000)
        .stderr(Stdio::piped())
        .spawn()
        .context("Failed to start 7-Zip extraction process")?;

    let stderr = child
        .stderr
        .take()
        .ok_or(err!("Failed to capture stderr"))?;

    let tx_clone = tx.clone();
    let handle = tokio::task::spawn(async move {
        let mut stderr = tokio::process::ChildStderr::from_std(stderr)
            .map_err(|e| err!("Failed to convert stderr: {}", e))?;
        let mut buffer = [0; 1024];

        loop {
            match tokio::io::AsyncReadExt::read(&mut stderr, &mut buffer).await {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    if let Ok(output) = String::from_utf8(buffer[..n].to_vec())
                        && let Some(percent_str) = output.split('%').next()
                        && let Ok(percent) = percent_str.trim().parse::<u32>()
                    {
                        let _ = tx_clone.send(percent).await;
                    }
                }
            }
        }
        Ok::<(), Error>(())
    });

    let status = child.wait().context("Failed to wait for 7-Zip process")?;
    if !status.success() {
        return Err(err!("7-Zip extraction failed"));
    }
    handle
        .await
        .map_err(|_| err!("Task join failed"))
        .context("Failed to join 7-Zip stderr reader task")??;

    Ok(())
}

#[must_use]
pub fn parse_7z_output(output: &str) -> Vec<String> {
    let mut result = Vec::new();
    let mut is_output_section = false;

    for line in output.lines() {
        if line.contains("------------------------") {
            is_output_section = !is_output_section;
            continue;
        }

        if is_output_section && line.len() >= 53 {
            let filename = line[53..].trim();
            if !filename.is_empty() {
                let mut final_filename = filename.to_owned();
                if line.len() >= 25 {
                    let attr = &line[20..25];

                    if attr.starts_with('D') && !final_filename.ends_with('\\') {
                        final_filename.push('\\');
                    }
                }
                result.push(final_filename);
            }
        }
    }
    result
}
