use crate::prelude::*;

struct AppPorter;

#[async_trait]
impl PorterProvider for AppPorter {}
