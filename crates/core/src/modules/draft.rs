pub use inner::{Draft, InstallDraft};

mod inner {
    use crate::{
        entry::EntryInput,
        operation::InstallOperation,
        porter::{ConfigResult, Porter},
        prelude::*,
    };

    #[derive(Debug, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub enum Draft {
        Install(Box<InstallDraft>),
    }

    #[derive(Debug, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct InstallDraft {
        pub(crate) porter: Porter,
        pub(crate) entry_input: Option<EntryInput>,
        pub(crate) config_result: Option<ConfigResult>,
        pub(crate) operation: Option<InstallOperation>,
    }
}
