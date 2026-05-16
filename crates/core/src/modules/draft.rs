pub use inner::{Draft, InstallDraft};

mod inner {
    use crate::{
        entry::EntryInput,
        operation::InstallOperation,
        porter::{ConfigValues, Porter, SelectResults},
        prelude::*,
    };

    #[derive(Debug, Deserialize, Eq, PartialEq, Serialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub enum Draft {
        Install(Box<InstallDraft>),
    }

    #[derive(Debug, Deserialize, Eq, PartialEq, Serialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct InstallDraft {
        pub(crate) porter: Porter,
        pub(crate) entry_input: Option<EntryInput>,
        pub(crate) select_results: Option<SelectResults>,
        pub(crate) config_values: Option<ConfigValues>,
        pub(crate) operation: Option<InstallOperation>,
    }
}
