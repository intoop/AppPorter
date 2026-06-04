use oxc::{
    allocator::Allocator,
    codegen::{Codegen, CodegenOptions},
    parser::{Parser, ParserReturn},
    semantic::SemanticBuilder,
    span::SourceType,
    transformer::{TransformOptions, Transformer},
};

use crate::prelude::*;

#[tracing::instrument(skip(ts_code), err)]
pub fn to_js(ts_code: &str) -> Result<String> {
    let allocator = Allocator::default();
    let source_type = SourceType::ts().with_module(true);
    let source_path = Path::new("example.ts");

    let ParserReturn {
        mut program,
        mut errors,
        ..
    } = Parser::new(&allocator, ts_code, source_type).parse();

    if !errors.is_empty() {
        return Err(UtilsError::CompilationFailed {
            stage: "TypeScript parsing",
            diagnostics: format!("{errors:?}"),
        }
        .into());
    }

    let semantic_return = SemanticBuilder::new()
        .with_excess_capacity(2.0)
        .build(&program);

    errors.extend(semantic_return.errors);
    if !errors.is_empty() {
        return Err(UtilsError::CompilationFailed {
            stage: "TypeScript semantic analysis",
            diagnostics: format!("{errors:?}"),
        }
        .into());
    }

    let transform_options = TransformOptions {
        typescript: oxc::transformer::TypeScriptOptions::default(),
        ..Default::default()
    };

    let transformer_return = Transformer::new(&allocator, source_path, &transform_options)
        .build_with_scoping(semantic_return.semantic.into_scoping(), &mut program);

    if !transformer_return.errors.is_empty() {
        return Err(UtilsError::CompilationFailed {
            stage: "TypeScript transformation",
            diagnostics: format!("{:?}", transformer_return.errors),
        }
        .into());
    }

    let codegen_options = CodegenOptions::default();
    let codegen_return = Codegen::new().with_options(codegen_options).build(&program);

    Ok(codegen_return.code)
}
