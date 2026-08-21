use crate::{
    config::{Config, Field, FieldType, Section},
    input::Input,
    instance::{EntryPointTarget, Instance},
    porter::Porter,
    prelude::*,
    resource::Resource,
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

        if let Some(fs) = &input_value.fs
            && fs.is_dir
        {
            let config = Config(vec![Section {
                id: None,
                fields: vec![Field {
                    id: "exe_path".into(),
                    r#type: FieldType::ChildPath {
                        extensions: ["exe", "ps1", "bat", "cmd"].map(String::from).into(),
                        default: None,
                    },
                }],
            }]);
        } else {
            return Err(Error::UnsupportedInputValue);
        }

        todo!()
    }
}
