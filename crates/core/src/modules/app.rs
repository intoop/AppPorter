pub use database::AppDatabase;
pub use inner::App;

mod database;

mod inner {
    use appporter_utils::{id, types::ExecutableType};

    use crate::{prelude::*, transaction::tasks::TaskList};

    #[derive(Debug, Serialize, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct App {
        pub(crate) id: String,

        pub(crate) created_at: String,
        pub(crate) updated_at: String,
        pub(crate) last_checked_at: String,

        pub(crate) name: String,
        pub(crate) icon: Option<String>,
        pub(crate) publisher: Option<String>,
        pub(crate) version: Option<String>,

        pub(crate) porter_identifier: String,
        pub(crate) porter_version: String,

        pub(crate) entry_points: Vec<EntryPoint>,

        pub(crate) forward_tasks: Vec<TaskList>,
        pub(crate) inverse_tasks: Vec<TaskList>,
    }

    impl App {
        pub fn refresh(&mut self) -> Result<()> {
            if self.id.is_empty() {
                self.id = id::generate()?;
            }
            if self.created_at.is_empty() {
                self.created_at = chrono::Utc::now().to_rfc3339();
            }
            self.updated_at = chrono::Utc::now().to_rfc3339();
            Ok(())
        }
    }

    #[derive(Debug, Serialize, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub(crate) struct EntryPoint {
        pub(crate) name: String,
        pub(crate) target: EntryPointTarget,
        pub(crate) is_primary: bool,
    }

    #[derive(Debug, Serialize, Deserialize, Type)]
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
}
