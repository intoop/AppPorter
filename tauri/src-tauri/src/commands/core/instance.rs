use appporter_core::instance::{Instance, InstanceDatabase};

use crate::prelude::*;

#[command(async)]
#[specta]
#[tracing::instrument(err, fields(trace_id = next_trace_id()))]
pub(crate) async fn init_instance_database() -> CommandResult<Vec<Instance>> {
    let database = InstanceDatabase::init().await?;
    Ok(database.list().await?)
}
