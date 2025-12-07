use std::{os::windows::io::AsRawHandle, sync::Arc};

use tokio::sync::Mutex;
use windows::Win32::{
    Foundation::HANDLE,
    Storage::FileSystem::{
        LOCKFILE_EXCLUSIVE_LOCK, LOCKFILE_FAIL_IMMEDIATELY, LockFileEx, UnlockFile,
    },
};

use crate::prelude::*;

pub(crate) struct FileLock {
    path: PathBuf,
    file: Arc<Mutex<Option<std::fs::File>>>,
    locked: Arc<Mutex<bool>>,
    pid: u32,
}

#[derive(Serialize, Deserialize)]
struct LockMetadata {
    pid: u32,
    timestamp: u64,
}

impl FileLock {
    pub(crate) async fn try_acquire(lock_path: PathBuf, timeout_secs: u64) -> Result<Self> {
        fs::create_dir_all(
            lock_path
                .parent()
                .ok_or_else(|| anyhow::anyhow!("Invalid lock path"))?,
        )
        .await?;

        Self::clean_stale_lock(&lock_path).await?;

        let start = std::time::Instant::now();
        let timeout = std::time::Duration::from_secs(timeout_secs);
        let lock_path_clone = lock_path.clone();

        let file = tokio::task::spawn_blocking(move || {
            loop {
                match std::fs::OpenOptions::new()
                    .write(true)
                    .create(true)
                    .truncate(false)
                    .open(&lock_path_clone)
                {
                    Ok(file) => {
                        let handle = HANDLE(file.as_raw_handle() as *mut _);

                        let result = unsafe {
                            let mut overlapped: windows::Win32::System::IO::OVERLAPPED =
                                std::mem::zeroed();
                            LockFileEx(
                                handle,
                                LOCKFILE_EXCLUSIVE_LOCK | LOCKFILE_FAIL_IMMEDIATELY,
                                Some(0),
                                u32::MAX,
                                u32::MAX,
                                &mut overlapped,
                            )
                        };

                        if result.is_ok() {
                            let pid = std::process::id();
                            let lock_data =
                                format!("pid:{}\ntime:{}", pid, chrono::Utc::now().to_rfc3339());
                            let _ = std::fs::write(&lock_path_clone, lock_data);
                            return Ok(file);
                        }

                        if start.elapsed() >= timeout {
                            return Err(err!(
                                "Failed to acquire lock: timeout after {} seconds",
                                timeout_secs
                            ));
                        }
                    }
                    Err(e) => {
                        if start.elapsed() >= timeout {
                            return Err(err!("Failed to open lock file: {}", e));
                        }
                    }
                }

                std::thread::sleep(std::time::Duration::from_millis(100));
            }
        })
        .await??;

        let pid = std::process::id();
        let metadata = LockMetadata {
            pid,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        };

        let metadata_path = lock_path.with_extension("lock.meta");
        let _ = std::fs::write(&metadata_path, serde_json::to_string(&metadata)?);

        Ok(FileLock {
            path: lock_path,
            file: Arc::new(Mutex::new(Some(file))),
            locked: Arc::new(Mutex::new(true)),
            pid,
        })
    }

    async fn clean_stale_lock(lock_path: &Path) -> Result<()> {
        if !lock_path.exists() {
            return Ok(());
        }

        let metadata_path = lock_path.with_extension("lock.meta");
        if metadata_path.exists() {
            if let Ok(content) = fs::read_to_string(&metadata_path).await {
                if let Ok(lock_meta) = serde_json::from_str::<LockMetadata>(&content) {
                    if !Self::is_process_running(lock_meta.pid) {
                        eprintln!(
                            "Removing stale lock file: {:?} (PID {} not running)",
                            lock_path, lock_meta.pid
                        );
                        let _ = fs::remove_file(lock_path).await;
                        let _ = fs::remove_file(&metadata_path).await;
                        return Ok(());
                    }

                    let now = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_secs();
                    if now - lock_meta.timestamp > 600 {
                        eprintln!(
                            "Removing very old lock file: {:?} (age: {}s)",
                            lock_path,
                            now - lock_meta.timestamp
                        );
                        let _ = fs::remove_file(lock_path).await;
                        let _ = fs::remove_file(&metadata_path).await;
                        return Ok(());
                    }
                }
            }
        }

        if let Ok(metadata) = fs::metadata(lock_path).await
            && let Ok(modified) = metadata.modified()
            && let Ok(elapsed) = modified.elapsed()
            && elapsed.as_secs() > 600
        {
            eprintln!(
                "Removing very old lock file without metadata: {:?} (age: {}s)",
                lock_path,
                elapsed.as_secs()
            );
            let _ = fs::remove_file(lock_path).await;
            return Ok(());
        }

        let lock_path_clone = lock_path.to_path_buf();
        let can_acquire = tokio::task::spawn_blocking(move || {
            if let Ok(file) = std::fs::OpenOptions::new()
                .write(true)
                .open(&lock_path_clone)
            {
                let handle = HANDLE(file.as_raw_handle() as *mut _);
                let result = unsafe {
                    let mut overlapped: windows::Win32::System::IO::OVERLAPPED = std::mem::zeroed();
                    LockFileEx(
                        handle,
                        LOCKFILE_EXCLUSIVE_LOCK | LOCKFILE_FAIL_IMMEDIATELY,
                        Some(0),
                        u32::MAX,
                        u32::MAX,
                        &mut overlapped,
                    )
                };

                if result.is_ok() {
                    unsafe {
                        let _ = UnlockFile(handle, 0, 0, u32::MAX, u32::MAX);
                    }
                    return true;
                }
            }
            false
        })
        .await?;

        if can_acquire {
            eprintln!("Removing abandoned lock file: {:?}", lock_path);
            let _ = fs::remove_file(lock_path).await;
        }

        Ok(())
    }

    fn is_process_running(pid: u32) -> bool {
        use std::process::Command;

        if cfg!(target_os = "windows") {
            let output = Command::new("tasklist")
                .args([" /FI", &format!("PID eq {}", pid), "/NH"])
                .output();

            if let Ok(output) = output {
                let output_str = String::from_utf8_lossy(&output.stdout);
                return output_str.contains(&pid.to_string());
            }
        }

        false
    }
}

impl Drop for FileLock {
    fn drop(&mut self) {
        let path = self.path.clone();
        let locked = self.locked.clone();
        let file = self.file.clone();

        tokio::spawn(async move {
            let mut is_locked = locked.lock().await;
            if *is_locked {
                *is_locked = false;
                let mut file_guard = file.lock().await;
                if let Some(f) = file_guard.take() {
                    let handle = HANDLE(f.as_raw_handle() as *mut _);
                    unsafe {
                        let _ = UnlockFile(handle, 0, 0, u32::MAX, u32::MAX);
                    }
                    drop(f);
                }
                let _ = fs::remove_file(&path).await;
                let metadata_path = path.with_extension("lock.meta");
                let _ = fs::remove_file(&metadata_path).await;
            }
        });
    }
}
