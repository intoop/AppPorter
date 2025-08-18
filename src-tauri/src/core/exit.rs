use crate::prelude::*;

pub async fn exit(code: i32) -> Result<()> {
    let temp_dir = std::env::temp_dir().join("PackPorter");
    if fs::metadata(&temp_dir).await.is_ok() {
        fs::remove_dir_all(&temp_dir).await?;
    }
    std::process::exit(code);
}
