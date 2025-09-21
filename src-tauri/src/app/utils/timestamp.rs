use crate::prelude::*;

#[command(async)]
#[specta]
pub(crate) async fn get_timestamp() -> String {
    chrono::Utc::now().to_rfc3339()
}
