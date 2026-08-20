use crate::prelude::*;
use appporter_core::{input::Input, porter};

#[command(async)]
#[specta]
#[tracing::instrument(skip(input), fields(trace_id = next_trace_id()))]
pub(crate) fn get_matching_porters(input: Input) -> Vec<porter::Manifest> {
    porter::get_matching_porters(&input)
}
