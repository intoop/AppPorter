use appporter_core::draft::{Draft, GlobalDrafts};

use crate::prelude::*;

#[command(async)]
#[specta]
pub(crate) async fn add_draft(draft: Draft) -> Result<()> {
    GlobalDrafts::add(draft).await.e()
}

#[command(async)]
#[specta]
pub(crate) async fn remove_draft(identifier: &str) -> Result<()> {
    GlobalDrafts::remove(identifier).await.e()
}
