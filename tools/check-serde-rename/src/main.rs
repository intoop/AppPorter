use std::{fs, path::Path};

use syn::{Attribute, Item, LitStr};
use walkdir::WalkDir;

fn has_camel_case_rename_all(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| {
        if !attr.path().is_ident("serde") {
            return false;
        }

        let mut found = false;

        let _ = attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("rename_all") {
                let value = meta.value()?;
                let lit: LitStr = value.parse()?;
                if lit.value() == "camelCase" {
                    found = true;
                }
            }
            Ok(())
        });

        found
    })
}

fn has_serde_derive(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| {
        if !attr.path().is_ident("derive") {
            return false;
        }

        let mut found = false;

        let _ = attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("Serialize") || meta.path.is_ident("Deserialize") {
                found = true;
            }

            if meta
                .path
                .segments
                .last()
                .is_some_and(|seg| seg.ident == "Serialize" || seg.ident == "Deserialize")
            {
                found = true;
            }

            Ok(())
        });

        found
    })
}

fn check_file(path: &Path) {
    let Ok(src) = fs::read_to_string(path) else {
        return;
    };

    let Ok(file) = syn::parse_file(&src) else {
        eprintln!("failed to parse: {}", path.display());
        return;
    };

    for item in file.items {
        match item {
            Item::Struct(s)
                if has_serde_derive(&s.attrs) && !has_camel_case_rename_all(&s.attrs) =>
            {
                println!("{} struct {}", path.display(), s.ident);
            }
            Item::Enum(e) if has_serde_derive(&e.attrs) && !has_camel_case_rename_all(&e.attrs) => {
                println!("{} enum {}", path.display(), e.ident);
            }
            _ => {}
        }
    }
}

fn main() {
    for entry in WalkDir::new("./crates")
        .into_iter()
        .filter_map(Result::ok)
        .filter(|e| e.path().extension().is_some_and(|ext| ext == "rs"))
    {
        check_file(entry.path());
    }
}
