pub(crate) mod portable_app;
pub(crate) mod utils {
    pub(crate) mod exe;
}

use crate::{input::Input, instance::Instance, prelude::*, resource::Resource};
use std::{fmt::Debug, sync::LazyLock};

const REGISTRY: &[(&str, &dyn Porter)] = &[(
    include_str!("porter/portable_app.json"),
    &portable_app::PortableApp,
)];

pub(crate) static ALL: LazyLock<Vec<(Manifest, &'static dyn Porter)>> = LazyLock::new(|| {
    REGISTRY
        .iter()
        .filter_map(|(source, porter)| Some((serde_json::from_str(source).ok()?, *porter)))
        .collect()
});

#[must_use]
pub fn get_matching_porters(input: &Input) -> Vec<Manifest> {
    let mut context = cel::Context::default();
    if let Ok(cel::Value::Map(map)) = cel::to_value(input) {
        for (key, value) in map.map.iter() {
            context.add_variable_from_value(key.to_string(), value.clone());
        }
    }

    ALL.iter()
        .filter(|(manifest, _)| {
            matches!(
                cel::Program::compile(&manifest.matches)
                    .ok()
                    .and_then(|program| program.execute(&context).ok()),
                Some(cel::Value::Bool(true))
            )
        })
        .map(|(manifest, _)| manifest.clone())
        .collect()
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Manifest {
    pub(crate) identifier: String,
    pub(crate) name: String,
    #[serde(default)]
    pub(crate) icon: Option<String>,
    pub(crate) version: String,
    pub(crate) author: String,
    pub(crate) description: String,
    pub(crate) matches: String,
}

#[async_trait]
pub(crate) trait Porter: Send + Sync + Debug {
    async fn declare(
        &self,
        input_value: Input,
        instance_id: &str,
    ) -> Result<(Instance, Vec<Resource>)>;
}

#[cfg(test)]
mod tests {
    #[test]
    fn manifests_are_valid() {
        assert_eq!(super::ALL.len(), super::REGISTRY.len());
        for (manifest, _) in super::ALL.iter() {
            assert!(!manifest.identifier.is_empty());
            assert!(cel::Program::compile(&manifest.matches).is_ok());
        }
    }
}
