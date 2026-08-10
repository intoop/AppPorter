use crate::{plugin::runtime::JsCtxExt as _, prelude::*};
use rquickjs::{
    Ctx,
    function::{Async, Func},
};
use serde_json::Value as JsonValue;
use tokio::sync::{mpsc, oneshot};

#[derive(Debug, Clone, Default, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Config(Vec<Section>);

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
struct Section {
    label_key: Option<String>,
    config: Vec<Field>,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
struct Field {
    name: String,
    label_key: Option<String>,
    r#type: FieldType,
    default: Option<JsonValue>,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
enum FieldType {
    String,
    Number,
    Bool,
    Select(SelectField),

    Subdirectory(SubdirectoryField),
    ExecutableType,
    Scope,
    Path,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
struct SelectField {
    r#type: SelectType,
    options: Vec<String>,
    expended_by_default: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
enum SelectType {
    Single,
    Multiple,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
struct SubdirectoryField {
    extensions: Vec<String>,
    expended_by_default: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ConfigValue(pub JsonValue);

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ConfigPagePayload {
    pub id: Uuid,
    pub config: Config,
}

#[derive(Debug)]
pub struct ConfigPageRequest {
    pub payload: ConfigPagePayload,
    pub response: oneshot::Sender<ConfigValue>,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ConfigValuePayload {
    pub id: Uuid,
    pub config_value: ConfigValue,
}

#[tracing::instrument(skip(ctx, tx_config_page), err)]
pub(super) fn config_page_bridge(
    ctx: &Ctx<'_>,
    tx_config_page: mpsc::Sender<ConfigPageRequest>,
) -> Result<()> {
    let define_config_page = Func::from(Async(move |config: rquickjs::Value<'_>| {
        let tx_config_page = tx_config_page.clone();
        let config = rquickjs_serde::from_value(config).map_err(|err| {
            rquickjs::Error::new_from_js_message(
                "config page value",
                "config page value",
                err.to_string(),
            )
        });
        async move {
            let config: Config = config?;
            let id = Uuid::new_v4();
            let (tx_config_value, rx_config_value) = oneshot::channel();
            let request = ConfigPageRequest {
                payload: ConfigPagePayload { id, config },
                response: tx_config_value,
            };

            tx_config_page.send(request).await.map_err(|_| {
                rquickjs::Error::new_from_js_message(
                    "config page request",
                    "config page response",
                    "config page receiver was dropped",
                )
            })?;

            let config_value = rx_config_value.await.map_err(|_| {
                rquickjs::Error::new_from_js_message(
                    "config page response",
                    "config value",
                    "config page response sender was dropped",
                )
            })?;

            let value = serde_json::to_string(&config_value).map_err(|err| {
                rquickjs::Error::new_from_js_message("config page value", "json", err.to_string())
            })?;

            Ok::<String, rquickjs::Error>(value)
        }
    }));

    ctx.e(ctx
        .globals()
        .set("__appporterDefineConfigPage", define_config_page))?;

    Ok(())
}
