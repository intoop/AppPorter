use crate::{
    prelude::*,
    task::{impl_enum, impl_handle_enum},
};

#[derive(Debug, Clone)]
pub(crate) enum Task {}
impl_enum!(Task {});

#[derive(Debug)]
pub(crate) enum Handle {}
impl_handle_enum!(Handle {});
