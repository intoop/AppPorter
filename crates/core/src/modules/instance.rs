pub use database::InstanceDatabase;

mod database;

use appporter_shared::types::ExecutableType;

use crate::{prelude::*, transaction::tasks::TaskList};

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

    pub(crate) forward_tasks: Vec<TaskList>,
    pub(crate) inverse_tasks: Vec<TaskList>,
}

impl Instance {
    pub(crate) fn from(
        new_instance: NewInstance,
        porter_identifier: String,
        porter_version: String,
        forward_tasks: Vec<TaskList>,
        inverse_tasks: Vec<TaskList>,
    ) -> Self {
        let mut instance = Self {
            id: Uuid::new_v4(),
            created_at: chrono::Utc::now().to_rfc3339(),
            updated_at: chrono::Utc::now().to_rfc3339(),
            last_checked_at: String::new(),
            name: new_instance.name,
            icon: new_instance.icon,
            author: new_instance.author,
            version: new_instance.version,
            porter_identifier,
            porter_version,
            entry_points: new_instance.entry_points,
            forward_tasks,
            inverse_tasks,
        };
        instance.refresh();
        instance
    }

    pub fn refresh(&mut self) {
        self.updated_at = chrono::Utc::now().to_rfc3339();
    }
}

#[derive(Debug, Default, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct NewInstance {
    pub(crate) id: Uuid,
    pub(crate) name: String,
    pub(crate) icon: Option<String>,
    pub(crate) author: Option<String>,
    pub(crate) version: Option<String>,

    pub(crate) entry_points: Vec<EntryPoint>,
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
