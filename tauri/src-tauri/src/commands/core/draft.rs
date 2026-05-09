use appporter_core::draft::{Draft, Drafts, GlobalDrafts};

use crate::prelude::*;

#[command(async)]
#[specta]
pub(crate) async fn list_drafts() -> Result<Drafts> {
    GlobalDrafts::list().await.e()
}

#[command(async)]
#[specta]
pub(crate) async fn add_drafts(draft: Draft) -> Result<()> {
    GlobalDrafts::add(draft).await.e()
}

#[command(async)]
#[specta]
pub(crate) async fn update_drafts(id: &str, updated_draft: Draft) -> Result<()> {
    GlobalDrafts::update(id, updated_draft).await.e()
}

#[command(async)]
#[specta]
pub(crate) async fn remove_drafts(id: &str) -> Result<()> {
    GlobalDrafts::remove(id).await.e()
}
