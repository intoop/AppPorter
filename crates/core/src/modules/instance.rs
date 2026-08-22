use crate::{prelude::*, resource::Resource, task::Task};

#[derive(Debug, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Instance {
    pub(crate) id: Uuid,

    pub(crate) created_at: String,
    pub(crate) updated_at: String,
    pub(crate) last_checked_at: String,

    pub(crate) name: String,
    pub(crate) icon: Option<String>,
    pub(crate) author: Option<String>,
    pub(crate) version: Option<String>,

    pub(crate) porter_identifier: String,
    pub(crate) porter_version: String,

    pub(crate) entry_points: Vec<EntryPoint>,

    pub(crate) resources: Vec<Resource>,
}

impl Instance {
    pub(crate) fn from(
        instance_id: Uuid,
        simple_instance: SimpleInstance,
        porter_identifier: String,
        porter_version: String,
    ) -> Self {
        let mut instance = Self {
            id: instance_id,
            created_at: chrono::Utc::now().to_rfc3339(),
            updated_at: chrono::Utc::now().to_rfc3339(),
            last_checked_at: String::new(),
            name: simple_instance.name,
            icon: simple_instance.icon,
            author: simple_instance.author,
            version: simple_instance.version,
            porter_identifier,
            porter_version,
            entry_points: simple_instance.entry_points,
            resources: simple_instance.resources,
        };
        instance.refresh();
        instance
    }

    pub fn refresh(&mut self) {
        self.updated_at = chrono::Utc::now().to_rfc3339();
    }
}

#[derive(Debug, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EntryPoint {
    pub(crate) name: String,
    pub(crate) target: EntryPointTarget,
    pub(crate) is_primary: bool,
}

#[derive(Debug, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub(crate) enum EntryPointTarget {
    #[serde(rename_all = "camelCase")]
    Command {
        command: String,
        arguments: Vec<String>,
        working_directory: Option<PathBuf>,
        executable_type: ExecutableType,
    },
    #[serde(rename_all = "camelCase")]
    Url { url: String },
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum ExecutableType {
    Gui,
    Cli,
}

#[derive(Debug, Default, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SimpleInstance {
    pub(crate) id: Uuid,
    pub(crate) name: String,
    pub(crate) icon: Option<String>,
    pub(crate) author: Option<String>,
    pub(crate) version: Option<String>,

    pub(crate) entry_points: Vec<EntryPoint>,

    pub(crate) resources: Vec<Resource>,
}
