use appporter_core::moderator;

use crate::prelude::*;

#[command(async)]
#[specta]
pub(crate) async fn moderator(input: &str) -> Result<moderator::ModeratorResponse> {
    moderator::resolve(input).await.map_cmd_err()
}
