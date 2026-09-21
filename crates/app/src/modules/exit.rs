use crate::prelude::*;

#[tracing::instrument]
pub fn exit(code: i32) -> Result<()> {
    let temp_dir = std::env::temp_dir().join("AppPorter");
    if temp_dir.exists() {
        std::fs::remove_dir_all(&temp_dir)?;
    }
    std::process::exit(code);
}
