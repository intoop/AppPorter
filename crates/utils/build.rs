#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    let profile = env::var("PROFILE").unwrap();
    let profile_arg = match profile.as_str() {
        "release" => "--release",
        "debug" => "",
        _ => panic!("Unknown build profile: {profile}"),
    };

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let shim_project_dir = manifest_dir.parent().unwrap().join("crates").join("shim");

    let mut cmd = Command::new("cargo");
    cmd.arg("build")
        .args([profile_arg])
        .current_dir(&shim_project_dir);

    let status = cmd.status().expect("Failed to compile shim");
    assert!(status.success(), "Shim compilation failed");

    let target_path = shim_project_dir
        .join("target")
        .join("x86_64-pc-windows-msvc")
        .join(profile);
    let cli_path = target_path.join("appporter-shim-cli.exe");
    let gui_path = target_path.join("appporter-shim-gui.exe");

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    fs::copy(cli_path, out_dir.join("appporter-shim-cli.exe")).unwrap();
    fs::copy(gui_path, out_dir.join("appporter-shim-gui.exe")).unwrap();

    println!(
        "cargo:rerun-if-changed={}",
        shim_project_dir.join("src").display()
    );
}
