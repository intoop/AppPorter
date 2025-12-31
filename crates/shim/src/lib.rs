#![allow(unused_crate_dependencies)]

pub mod shim {
    use std::{
        env,
        process::{Command, exit},
    };

    pub fn run() -> Result<(), String> {
        let args: Vec<String> = env::args().skip(1).collect();

        let current_exe =
            env::current_exe().map_err(|e| format!("Could not get current path: {e}"))?;
        let shim_config = current_exe.with_extension("shim");

        let target_path = std::fs::read_to_string(&shim_config)
            .map_err(|_| format!("Configuration file missing: {}", shim_config.display()))?
            .trim()
            .to_string();

        let mut child = Command::new(&target_path)
            .args(&args)
            .spawn()
            .map_err(|e| format!("Failed to start '{target_path}': {e}"))?;

        let status = child
            .wait()
            .map_err(|e| format!("Error while running: {e}"))?;

        exit(status.code().unwrap_or(0));
    }
}
