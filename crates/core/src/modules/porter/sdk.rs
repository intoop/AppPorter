use std::io::Write as _;

use specta::datatype::Function;

#[test]
fn export() {
    let mut types = specta::TypeCollection::default();

    types
        .register::<crate::transaction::tasks::CategoryEnum<crate::transaction::tasks::Forward>>()
        .register::<crate::porter::Metadata>()
        .register::<crate::entry::Entries>()
        .register::<crate::entry::EntryInput>()
        .register::<crate::library::NewApp>()
        .register::<crate::operation::Operation>();

    specta_typescript::Typescript::default()
        .header("/* eslint-disable */\n// @ts-nocheck\n")
        .formatter(|file| {
            let content = std::fs::read_to_string(file)?;
            let new_content = content
                .replace("<M>", "")
                .replace("<Forward>", "")
                .replace("<Inverse>", "");
            std::fs::write(file, new_content)?;
            match std::fs::canonicalize(file) {
                Ok(path) => std::process::Command::new("cmd")
                    .arg("/C")
                    .arg("pnpm")
                    .arg("prettier")
                    .arg("--write")
                    .arg(path)
                    .output()
                    .map(|_| ())
                    .map_err(std::io::Error::other),
                Err(e) => Err(e),
            }
        })
        .bigint(specta_typescript::BigIntExportBehavior::BigInt)
        .export_to("../../porters/types/types.d.ts", &types)
        .unwrap();

    #[cfg(windows)]
    let functions = specta::function::collect_functions![
        crate::transaction::helper::definitions::get_file_metadata,
        crate::transaction::helper::definitions::extract_file,
        crate::transaction::helper::definitions::get_library,
        crate::transaction::helper::definitions::join_paths,
        crate::transaction::helper::definitions::generate_app_id,
        crate::transaction::helper::definitions::select_path,
        crate::transaction::helper::definitions::archive_select_path,
    ](&mut types);

    #[cfg(not(windows))]
    let functions = specta::function::collect_functions![](&mut types);

    export_functions_to_dts(&functions, "../../porters/types/types.d.ts").unwrap();
}

fn export_functions_to_dts<P: AsRef<std::path::Path>>(
    functions: &[Function],
    output_path: P,
) -> anyhow::Result<()> {
    let mut content = String::new();

    for function in functions {
        content.push('\n');
        content.push_str(&function_to_ts(function));
        content.push('\n');
    }

    let mut file = std::fs::OpenOptions::new().append(true).open(output_path)?;

    file.write_all(content.as_bytes())?;

    Ok(())
}

fn function_to_ts(func: &Function) -> String {
    let name = to_camel_case(func.name());

    let args: Vec<String> = func
        .args()
        .map(|(arg_name, arg_type)| {
            let ts_type = datatype_to_ts(arg_type);
            format!("{arg_name}: {ts_type}")
        })
        .collect();
    let args_str = args.join(", ");

    let return_type = match func.result() {
        Some(result) => match result {
            specta::datatype::FunctionResultVariant::Value(dt) => {
                let inner_type = datatype_to_ts(dt);
                if func.asyncness() {
                    format!("Promise<{inner_type}>")
                } else {
                    inner_type
                }
            }
            specta::datatype::FunctionResultVariant::Result(ok, _) => {
                let inner_type = datatype_to_ts(ok);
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

fn datatype_to_ts(dt: &specta::datatype::DataType) -> String {
    use specta::datatype::{DataType, PrimitiveType};

    match dt {
        DataType::Primitive(prim) => match prim {
            PrimitiveType::String | PrimitiveType::char => "string".to_string(),
            PrimitiveType::bool => "boolean".to_string(),
            _ => "number".to_string(),
        },
        DataType::Reference(ref_dt) => ref_dt.name().to_string(),
        DataType::List(list) => {
            format!("{}[]", datatype_to_ts(list.ty()))
        }
        DataType::Nullable(inner) => {
            format!("{} | null", datatype_to_ts(inner))
        }
        _ => "unknown".to_string(),
    }
}
