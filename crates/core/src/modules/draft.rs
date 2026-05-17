pub use inner::{Draft, InstallDraft, ModifyDraft, RepairDraft, UninstallDraft, UpdateDraft};

mod inner {
    use crate::{
        entry::EntryInput,
        porter::{ConfigResult, Porter},
        prelude::*,
    };

    #[derive(Debug, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub enum Draft {
        Install(Box<InstallDraft>),
        Uninstall(Box<UninstallDraft>),
        Repair(Box<RepairDraft>),
        Modify(Box<ModifyDraft>),
        Update(Box<UpdateDraft>),
    }

    #[derive(Debug, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct InstallDraft {
        pub(crate) porter: Porter,
        pub(crate) entry_input: Option<EntryInput>,
        pub(crate) config_result: Option<ConfigResult>,
    }

    #[derive(Debug, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct UninstallDraft {
        pub(crate) porter: Porter,
        pub(crate) app_id: String,
        pub(crate) config_result: Option<ConfigResult>,
    }

    #[derive(Debug, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct RepairDraft {
        pub(crate) porter: Porter,
        pub(crate) app_id: String,
        pub(crate) config_result: Option<ConfigResult>,
    }

    #[derive(Debug, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct ModifyDraft {
        pub(crate) porter: Porter,
        pub(crate) app_id: String,
        pub(crate) config_result: Option<ConfigResult>,
    }

    #[derive(Debug, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct UpdateDraft {
        pub(crate) porter: Porter,
        pub(crate) app_id: String,
        pub(crate) config_result: Option<ConfigResult>,
    }
}
