#![allow(unused_crate_dependencies)]

pub mod shim {
    use std::{
        env,
        ffi::OsStr,
        mem::size_of,
        os::windows::ffi::OsStrExt as _,
        path::{Path, PathBuf},
        process::exit,
        ptr,
    };

    use windows_sys::Win32::{
        Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE, WAIT_OBJECT_0},
        System::{
            Console::{
                GetStdHandle, STD_ERROR_HANDLE, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE,
                SetConsoleCtrlHandler,
            },
            JobObjects::{
                AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
                JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
                SetInformationJobObject,
            },
            Threading::{
                CREATE_SUSPENDED, CreateProcessW, GetExitCodeProcess, INFINITE,
                PROCESS_INFORMATION, ResumeThread, STARTF_USESTDHANDLES, STARTUPINFOW,
                WaitForSingleObject,
            },
        },
    };

    struct HandleGuard(HANDLE);
    impl Drop for HandleGuard {
        fn drop(&mut self) {
            if !self.0.is_null() && self.0 != INVALID_HANDLE_VALUE {
                unsafe { CloseHandle(self.0) };
            }
        }
    }

    pub fn to_wide_null<S: AsRef<OsStr> + ?Sized>(s: &S) -> Vec<u16> {
        s.as_ref().encode_wide().chain(std::iter::once(0)).collect()
    }

    fn quote_arg(arg: &str) -> String {
        if arg.is_empty() {
            return "\"\"".to_string();
        }
        if !arg.chars().any(|c| {
            matches!(
                c,
                ' ' | '\t'
                    | '"'
                    | '\n'
                    | '\r'
                    | '&'
                    | '|'
                    | '>'
                    | '<'
                    | '^'
                    | '('
                    | ')'
                    | '%'
                    | '!'
            )
        }) {
            return arg.to_string();
        }
        let mut res = String::with_capacity(arg.len() + 2);
        res.push('"');
        let mut bs = 0;
        for c in arg.chars() {
            match c {
                '\\' => bs += 1,
                '"' => {
                    for _ in 0..bs * 2 + 1 {
                        res.push('\\');
                    }
                    res.push('"');
                    bs = 0;
                }
                _ => {
                    for _ in 0..bs {
                        res.push('\\');
                    }
                    res.push(c);
                    bs = 0;
                }
            }
        }
        for _ in 0..bs * 2 {
            res.push('\\');
        }
        res.push('"');
        res
    }

    pub fn run() -> Result<i32, String> {
        unsafe { SetConsoleCtrlHandler(None, 1) };

        let exe = env::current_exe().map_err(|e| e.to_string())?;
        let cfg = std::fs::read_to_string(exe.with_extension("shim"))
            .map_err(|e| format!("Config error: {e}"))?;

        let (mut target_s, mut extra_args) = (None, None);
        for line in cfg.trim_start_matches('\u{feff}').lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                match k.trim() {
                    "path" => target_s = Some(v.trim().to_string()),
                    "args" => extra_args = Some(v.trim().to_string()),
                    _ => {}
                }
            } else if target_s.is_none() {
                target_s = Some(line.to_string());
            }
        }

        let target = PathBuf::from(target_s.ok_or("No target")?);
        let target = if target.is_absolute() {
            target
        } else {
            exe.parent().ok_or("No dir")?.join(target)
        };
        let target = target
            .canonicalize()
            .map_err(|e| format!("Resolve error: {e}"))?;

        let target = {
            let s = target.to_string_lossy();
            if let Some(s) = s.strip_prefix(r"\\?\") {
                PathBuf::from(if let Some(u) = s.strip_prefix(r"UNC\") {
                    format!(r"\\{}", u)
                } else {
                    s.to_string()
                })
            } else {
                target
            }
        };

        let ext = target.extension().and_then(|e| e.to_str()).unwrap_or("");
        let is_batch = ext.eq_ignore_ascii_case("bat") || ext.eq_ignore_ascii_case("cmd");
        let is_ps1 = ext.eq_ignore_ascii_case("ps1");

        let mut cmd = if is_batch {
            String::from("cmd.exe /d /s /c \"")
        } else if is_ps1 {
            String::from("powershell.exe -NoProfile -ExecutionPolicy Bypass -File ")
        } else {
            String::new()
        };

        let target_s = target.to_string_lossy();
        cmd.push_str(&quote_arg(&target_s));
        if let Some(a) = extra_args {
            cmd.push(' ');
            cmd.push_str(&a);
        }
        for a in env::args().skip(1) {
            cmd.push(' ');
            cmd.push_str(&quote_arg(&a));
        }
        if is_batch {
            cmd.push('"');
        }

        let mut wide_cmd = to_wide_null(&cmd);
        if wide_cmd.len() > (if is_batch { 8191 } else { 32767 }) {
            return Err("Command too long".into());
        }

        let mut si: STARTUPINFOW = unsafe { std::mem::zeroed() };
        si.cb = size_of::<STARTUPINFOW>() as u32;
        let std_h = [
            unsafe { GetStdHandle(STD_INPUT_HANDLE) },
            unsafe { GetStdHandle(STD_OUTPUT_HANDLE) },
            unsafe { GetStdHandle(STD_ERROR_HANDLE) },
        ];
        if std_h
            .iter()
            .any(|&h| !h.is_null() && h != INVALID_HANDLE_VALUE)
        {
            si.dwFlags = STARTF_USESTDHANDLES;
            si.hStdInput = if !std_h[0].is_null() && std_h[0] != INVALID_HANDLE_VALUE {
                std_h[0]
            } else {
                ptr::null_mut()
            };
            si.hStdOutput = if !std_h[1].is_null() && std_h[1] != INVALID_HANDLE_VALUE {
                std_h[1]
            } else {
                ptr::null_mut()
            };
            si.hStdError = if !std_h[2].is_null() && std_h[2] != INVALID_HANDLE_VALUE {
                std_h[2]
            } else {
                ptr::null_mut()
            };
        }

        let job = unsafe { CreateJobObjectW(ptr::null(), ptr::null()) };
        let _job_guard = HandleGuard(job);
        if !job.is_null() && job != INVALID_HANDLE_VALUE {
            let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
            info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            unsafe {
                SetInformationJobObject(
                    job,
                    JobObjectExtendedLimitInformation,
                    &info as *const _ as *const _,
                    size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                );
            }
        }

        let mut pi: PROCESS_INFORMATION = unsafe { std::mem::zeroed() };
        let wd = target.parent().map(to_wide_null);
        let success = unsafe {
            CreateProcessW(
                ptr::null(),
                wide_cmd.as_mut_ptr(),
                ptr::null(),
                ptr::null(),
                if si.dwFlags & STARTF_USESTDHANDLES != 0 {
                    1
                } else {
                    0
                },
                CREATE_SUSPENDED,
                ptr::null(),
                wd.as_ref().map_or(ptr::null(), |v| v.as_ptr()),
                &si,
                &mut pi,
            )
        };

        if success == 0 {
            return Err(format!("Start failed: {}", std::io::Error::last_os_error()));
        }
        let _tg = HandleGuard(pi.hThread);
        let _pg = HandleGuard(pi.hProcess);

        if !job.is_null() && job != INVALID_HANDLE_VALUE {
            unsafe {
                AssignProcessToJobObject(job, pi.hProcess);
            }
        }
        unsafe {
            ResumeThread(pi.hThread);
        }
        if unsafe { WaitForSingleObject(pi.hProcess, INFINITE) } == WAIT_OBJECT_0 {
            let mut code = 0u32;
            if unsafe { GetExitCodeProcess(pi.hProcess, &mut code) } != 0 {
                return Ok(code as i32);
            }
        }
        Err("Wait failed".into())
    }
}
