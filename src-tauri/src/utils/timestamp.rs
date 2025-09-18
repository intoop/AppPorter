use crate::prelude::*;

#[command(async)]
#[specta]
pub async fn get_timestamp() -> String {
    chrono::Utc::now().to_rfc3339()
}
