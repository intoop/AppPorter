use crate::{
    config::config,
    input::Input,
    instance::{EntryPointTarget, Instance},
    porter::{Porter, utils::exe},
    prelude::*,
    provider::vfs::{Enum as _, Vfs},
    resource::{Resource, windows::fs::RelPath},
};
use appporter_shared::config_file::ConfigFile as _;

#[derive(Debug, Clone, Default, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PortableApp;

#[async_trait]
impl Porter for PortableApp {
    async fn declare(
        &self,
        input_value: Input,
        instance_id: &str,
    ) -> Result<(Instance, Vec<Resource>)> {
        let preferences = crate::preferences::Preferences::read().await?;

        let Some(fs) = &input_value.fs else {
            return Err(Error::UnsupportedInputValue);
        };

        let mut vfs = Vfs::from_path(&fs.path)?;

        // todo: exe detection logic

        config! {
            exe_path: ChildPath { extensions: ["exe", "ps1", "bat", "cmd"] },
        };

        let exe_path = RelPath::new(exe_path.split('/').filter(|segment| !segment.is_empty())); // todo
        let exe_details = exe::get_details(vfs.open(&exe_path)?, &exe_path)?;

        todo!()
    }
}
