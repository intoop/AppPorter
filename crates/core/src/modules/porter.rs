pub(crate) mod portable_app;
pub(crate) mod utils {
    pub(crate) mod exe;
}

use crate::{input::Input, instance::SimpleInstance, prelude::*};
use std::sync::LazyLock;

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

pub fn declare(identifier: &str, input_value: Input, instance_id: &Uuid) -> Result<SimpleInstance> {
    ALL.iter()
        .find(|(manifest, _)| manifest.identifier == identifier)
        .ok_or(Error::PorterNotFound)?
        .1
        .declare(input_value, instance_id)
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Manifest {
    pub identifier: String,
    pub name: String,
    #[serde(default)]
    pub icon: Option<String>,
    pub(crate) version: String,
    pub(crate) author: String,
    pub description: String,
    pub(crate) matches: String,
}

pub(crate) trait Porter: Send + Sync {
    fn declare(&self, input_value: Input, instance_id: &Uuid) -> Result<SimpleInstance>;
}
