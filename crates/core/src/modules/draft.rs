pub use inner::{Draft, InstallDraft};

mod inner {
    use crate::{
        entry::EntryInput,
        operation::InstallOperation,
        porter::{ConfigValues, Porter, SelectResults},
        prelude::*,
    };

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
    #[serde(rename_all = "snake_case")]
    pub enum Draft {
        Install(Box<InstallDraft>),
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
    #[serde(rename_all = "snake_case")]
    pub struct InstallDraft {
        pub(crate) porter: Porter,
        pub(crate) entry_input: Option<EntryInput>,
        pub(crate) select_results: Option<SelectResults>,
        pub(crate) config_values: Option<ConfigValues>,
        pub(crate) operation: Option<InstallOperation>,
    }
}
