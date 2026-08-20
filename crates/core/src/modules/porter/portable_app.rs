use crate::{
    config::{Field, FieldType, Section, config},
    input::{
        Input,
        matcher::{FsMatch, Match},
    },
    instance::{EntryPointTarget, Instance},
    porter::{Manifest, Porter, manifest},
    prelude::*,
    resource::Resource,
};
use appporter_utils::config_file::ConfigFile as _;

#[derive(Debug, Clone, Default, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PortableApp;

#[async_trait]
impl Porter for PortableApp {
    fn manifest(&self) -> Manifest {
        manifest!({
            identifier: "portable-app",
            name: "Portable App",
            icon: None,
            version: "0.2.0",
            author: "intoop",
            description: "Managing portable apps",
            matches: Match::HasFs,
        })
    }

    async fn declare(
        &self,
        input_value: Input,
        instance_id: &str,
    ) -> Result<(Instance, Vec<Resource>)> {
        let preferences = crate::preferences::Preferences::read().await?;

        if let Some(fs) = &input_value.fs
            && fs.is_dir
        {
            let config = config!([Section {
                id: None,
                fields: [Field {
                    id: "exe_path",
                    r#type: FieldType::ChildPath {
                        extensions: ["exe", "ps1", "bat", "cmd"],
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
