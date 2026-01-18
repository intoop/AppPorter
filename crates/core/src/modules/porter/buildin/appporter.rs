use async_trait::async_trait;

use crate::{
    porter::{InstallOperation, OptionalOperation, PorterProvider, RequiredOperation},
    prelude::*,
};

struct AppPorter;

#[async_trait]
impl PorterProvider for AppPorter {
    async fn install(&self) -> Result<InstallOperation> {
        Ok(InstallOperation { tasks: todo!() })
    }
    async fn uninstall(&self) -> Result<RequiredOperation> {
        Ok(RequiredOperation {
            deriving: true,
            tasks: todo!(),
        })
    }
    async fn update(
        &self,
        _old_source: &(dyn PorterProvider + Send + Sync),
    ) -> Result<OptionalOperation> {
        Ok(OptionalOperation {
            enabled: true,
            deriving: true,
            tasks: todo!(),
        })
    }
    async fn modify(
        &self,
        _old_source: &(dyn PorterProvider + Send + Sync),
    ) -> Result<OptionalOperation> {
        Ok(OptionalOperation {
            enabled: true,
            deriving: true,
            tasks: todo!(),
        })
    }
    async fn reintegrate(&self) -> Result<OptionalOperation> {
        Ok(OptionalOperation {
            enabled: true,
            deriving: true,
            tasks: todo!(),
        })
    }
    async fn repair(&self) -> Result<OptionalOperation> {
        Ok(OptionalOperation {
            enabled: true,
            deriving: true,
            tasks: todo!(),
        })
    }
}
