pub use database::AppDatabase;
pub use inner::{App, NewApp};

mod database;

mod inner {
    use appporter_shared::types::ExecutableType;
    use appporter_utils::id;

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
        pub(crate) fn from(
            new_app: NewApp,
            porter_identifier: String,
            porter_version: String,
            forward_tasks: Vec<TaskList>,
            inverse_tasks: Vec<TaskList>,
        ) -> Self {
            let mut app = Self {
                id: String::new(),
                created_at: String::new(),
                updated_at: String::new(),
                last_checked_at: String::new(),
                name: new_app.name,
                icon: new_app.icon,
                publisher: new_app.publisher,
                version: new_app.version,
                porter_identifier,
                porter_version,
                entry_points: new_app.entry_points,
                forward_tasks,
                inverse_tasks,
            };
            app.refresh();
            app
        }

        pub fn refresh(&mut self) {
            if self.id.is_empty() {
                self.id = id::generate().unwrap_or_default();
            }
            if self.created_at.is_empty() {
                self.created_at = chrono::Utc::now().to_rfc3339();
            }
            self.updated_at = chrono::Utc::now().to_rfc3339();
        }
    }

    #[derive(Debug, Default, Serialize, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct NewApp {
        pub(crate) name: String,
        pub(crate) icon: Option<String>,
        pub(crate) publisher: Option<String>,
        pub(crate) version: Option<String>,

        pub(crate) entry_points: Vec<EntryPoint>,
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
