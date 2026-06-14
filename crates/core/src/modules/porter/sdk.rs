#![allow(clippy::unwrap_used)]

use std::io::Write as _;

use specta::datatype::Function;

pub fn export() {
    let types_path = "./porters/types/types.d.ts";
    let helpers_path = "./porters/types/helpers.d.ts";

    let mut types = specta::TypeCollection::default();

    types
        .register::<crate::transaction::tasks::TaskList>()
        .register::<crate::porter::Metadata>()
        .register::<crate::porter::ConfigState>()
        .register::<crate::entry::Entries>()
        .register::<crate::entry::EntryInput>()
        .register::<crate::app::NewApp>()
        .register::<crate::operation::Operation>()
        .register::<crate::preferences::Preferences>()
        .register::<serde_json::Value>();

    #[cfg(windows)]
    types.register::<appporter_utils::windows::metadata::ExeDetails>();

    specta_typescript::Typescript::default()
        .bigint(specta_typescript::BigIntExportBehavior::BigInt)
        .export_to(types_path, &types)
        .unwrap();

    let functions = crate::porter::helpers::porter_helpers_specta(&mut types);
    export_functions_to_dts(&functions, helpers_path);

    format(types_path);
    format(helpers_path);
}

pub fn format(path: &str) {
    nullable_to_optional(path).unwrap();

    std::process::Command::new("cmd")
        .arg("/C")
        .arg("pnpm")
        .arg("prettier")
        .arg("--write")
        .arg(path)
        .output()
        .map(|_| ())
        .map_err(std::io::Error::other)
        .unwrap();
}

fn nullable_to_optional(path: &str) -> std::io::Result<()> {
    let mut content = std::fs::read_to_string(path)?;
    let mut search_start = 0;

    while let Some(relative_null_start) = content[search_start..].find("| null") {
        let null_start = search_start + relative_null_start;
        let line_start = content[..null_start]
            .rfind('\n')
            .map_or(0, |index| index + 1);

        if let Some(relative_colon_index) = content[line_start..null_start].rfind(':') {
            let colon_index = line_start + relative_colon_index;
            let before_colon = &content[line_start..colon_index];
            let replacement =
                if before_colon.ends_with(')') || before_colon.chars().rev().nth(1) == Some(')') {
                    ":?"
                } else {
                    "?:"
                };
            content.replace_range(colon_index..=colon_index, replacement);
            let shifted_null_start = null_start + 1;
            content.replace_range(shifted_null_start..shifted_null_start + "| null".len(), "");
            search_start = shifted_null_start;
        } else {
            search_start = null_start + "| null".len();
        }
    }

    std::fs::write(path, content)
}

fn export_functions_to_dts(functions: &[Function], output_path: &str) {
    let mut content = String::new();
    let mut imports = Vec::new();

    for function in functions {
        content.push('\n');
        content.push_str(&function_to_ts(function, &mut imports));
        content.push('\n');
    }

    if !imports.is_empty() {
        content.insert_str(
            0,
            &format!(
                "import type {{ {} }} from \"porter-types\";\n",
                imports.join(", ")
            ),
        );
    }

    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(output_path)
        .unwrap();

    file.write_all(content.as_bytes()).unwrap();
}

fn function_to_ts(func: &Function, imports: &mut Vec<String>) -> String {
    let name = to_camel_case(func.name());

    let args: Vec<String> = func
        .args()
        .map(|(arg_name, arg_type)| {
            let ts_type = datatype_to_ts(arg_type, imports);
            format!("{arg_name}: {ts_type}")
        })
        .collect();
    let args_str = args.join(", ");

    let return_type = match func.result() {
        Some(result) => match result {
            specta::datatype::FunctionResultVariant::Value(dt) => {
                let inner_type = datatype_to_ts(dt, imports);
                if func.asyncness() {
                    format!("Promise<{inner_type}>")
                } else {
                    inner_type
                }
            }
            specta::datatype::FunctionResultVariant::Result(ok, _) => {
                let inner_type = datatype_to_ts(ok, imports);
                if func.asyncness() {
                    format!("Promise<{inner_type}>")
                } else {
                    inner_type
                }
            }
        },
        None => {
            if func.asyncness() {
                "Promise<void>".to_string()
            } else {
                "void".to_string()
            }
        }
    };

    let docs = if func.docs().is_empty() {
        String::new()
    } else {
        format!("/**{} */\n", func.docs())
    };

    format!(
        "{}{}export function {}({}): {}",
        docs,
        if func.deprecated().is_some() {
            "/** @deprecated */\n"
        } else {
            ""
        },
        name,
        args_str,
        return_type
    )
}

fn to_camel_case(s: &str) -> String {
    let mut result = String::new();
    let mut next_upper = false;

    for (i, c) in s.chars().enumerate() {
        if c == '_' {
            next_upper = true;
        } else if next_upper {
            result.push(c.to_ascii_uppercase());
            next_upper = false;
        } else if i == 0 {
            result.push(c.to_ascii_lowercase());
        } else {
            result.push(c);
        }
    }

    result
}

fn datatype_to_ts(dt: &specta::datatype::DataType, imports: &mut Vec<String>) -> String {
    use specta::datatype::{DataType, PrimitiveType};

    match dt {
        DataType::Primitive(prim) => match prim {
            PrimitiveType::String | PrimitiveType::char => "string".to_string(),
            PrimitiveType::bool => "boolean".to_string(),
            _ => "number".to_string(),
        },
        DataType::Reference(ref_dt) => {
            let name = ref_dt.name().as_ref().to_owned();
            if !imports.contains(&name) {
                imports.push(name.clone());
            }
            name
        }
        DataType::List(list) => {
            format!("{}[]", datatype_to_ts(list.ty(), imports))
        }
        DataType::Nullable(inner) => {
            format!("{} | null", datatype_to_ts(inner, imports))
        }
        _ => "unknown".to_string(),
    }
}
