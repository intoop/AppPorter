pub use inner::{
    Draft, InstallDraft, ModifyDraft, PlanConfigResult, RepairDraft, UninstallDraft, UpdateDraft,
};

mod inner {
    use crate::{
        entry::EntryInput,
        porter::Porter,
        prelude::*,
    };
    use serde_json::Value as JsonValue;

    #[derive(Debug, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub enum Draft {
        Install(Box<InstallDraft>),
        Uninstall(Box<UninstallDraft>),
        Update(Box<UpdateDraft>),
        Modify(Box<ModifyDraft>),
        Repair(Box<RepairDraft>),
    }

    #[derive(Debug, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct InstallDraft {
        pub(crate) porter: Porter,
        pub(crate) entry_input: Option<EntryInput>,
        pub(crate) config_result: Option<PlanConfigResult>,
    }

    #[derive(Debug, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct UninstallDraft {
        pub(crate) porter: Porter,
        pub(crate) app_id: String,
        pub(crate) config_result: Option<PlanConfigResult>,
    }

    #[derive(Debug, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct UpdateDraft {
        pub(crate) porter: Porter,
        pub(crate) app_id: String,
        pub(crate) config_result: Option<PlanConfigResult>,
    }

    #[derive(Debug, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct ModifyDraft {
        pub(crate) porter: Porter,
        pub(crate) app_id: String,
        pub(crate) config_result: Option<PlanConfigResult>,
    }

    #[derive(Debug, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct RepairDraft {
        pub(crate) porter: Porter,
        pub(crate) app_id: String,
        pub(crate) config_result: Option<PlanConfigResult>,
    }

    #[derive(Debug, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct PlanConfigResult {
        pub(crate) state: JsonValue,
        pub(crate) config: JsonValue,
    }
}
