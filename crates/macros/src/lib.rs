use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::{
    Error, Expr, Ident, LitStr, Result, Token, braced, bracketed,
    parse::{Parse, ParseStream},
    parse_macro_input,
    punctuated::Punctuated,
    token::{Brace, Bracket},
};

#[proc_macro]
pub fn config(input: TokenStream) -> TokenStream {
    let page = parse_macro_input!(input as Page);

    match page.expand() {
        Ok(tokens) => tokens.into(),
        Err(error) => error.to_compile_error().into(),
    }
}

struct Page {
    sections: Vec<Section>,
}

struct Section {
    id: Option<LitStr>,
    anonymous_group: bool,
    fields: Vec<Field>,
}

struct Field {
    name: Ident,
    kind: Ident,
    arguments: Vec<Argument>,
    default: Option<Expr>,
}

struct Argument {
    name: Ident,
    values: Option<Vec<Expr>>,
    value: Option<Expr>,
}

impl Parse for Page {
    fn parse(input: ParseStream) -> Result<Self> {
        let mut sections: Vec<Section> = Vec::new();

        while !input.is_empty() {
            if input.peek(LitStr) || input.peek(Brace) {
                let id = if input.peek(LitStr) {
                    Some(input.parse()?)
                } else {
                    None
                };
                let content;
                braced!(content in input);

                sections.push(Section {
                    id,
                    anonymous_group: false,
                    fields: Punctuated::<Field, Token![,]>::parse_terminated(&content)?
                        .into_iter()
                        .collect(),
                });
            } else {
                let field = input.parse()?;

                match sections.last_mut() {
                    Some(section) if section.anonymous_group => section.fields.push(field),
                    _ => sections.push(Section {
                        id: None,
                        anonymous_group: true,
                        fields: vec![field],
                    }),
                }
            }

            if input.peek(Token![,]) {
                input.parse::<Token![,]>()?;
            }
        }

        Ok(Self { sections })
    }
}

impl Parse for Field {
    fn parse(input: ParseStream) -> Result<Self> {
        let name = input.parse()?;
        input.parse::<Token![:]>()?;
        let kind = input.parse()?;

        let arguments = if input.peek(Brace) {
            let content;
            braced!(content in input);
            Punctuated::<Argument, Token![,]>::parse_terminated(&content)?
                .into_iter()
                .collect()
        } else {
            Vec::new()
        };

        let default = if input.peek(Token![=]) {
            input.parse::<Token![=]>()?;
            Some(input.parse()?)
        } else {
            None
        };

        Ok(Self {
            name,
            kind,
            arguments,
            default,
        })
    }
}

impl Parse for Argument {
    fn parse(input: ParseStream) -> Result<Self> {
        let name = input.parse()?;

        if input.peek(Token![:]) {
            input.parse::<Token![:]>()?;
            if !input.peek(Bracket) {
                return Ok(Self {
                    name,
                    values: None,
                    value: Some(input.parse()?),
                });
            }
        }

        let values = if input.peek(Bracket) {
            let content;
            bracketed!(content in input);
            Some(
                Punctuated::<Expr, Token![,]>::parse_terminated(&content)?
                    .into_iter()
                    .collect(),
            )
        } else {
            None
        };

        Ok(Self {
            name,
            values,
            value: None,
        })
    }
}

impl Page {
    fn expand(&self) -> Result<TokenStream2> {
        let mut sections = Vec::new();
        let mut names = Vec::new();
        let mut bindings = Vec::new();

        for section in &self.sections {
            let id = section.id.as_ref().map_or_else(
                || quote!(::core::option::Option::None),
                |id| quote!(::core::option::Option::Some(::std::string::String::from(#id))),
            );

            let mut fields = Vec::new();
            for field in &section.fields {
                let (field_type, variant) = field.expand()?;
                let name = &field.name;
                let id = LitStr::new(&name.to_string(), name.span());

                fields.push(quote! {
                    ::appporter_core::config::Field {
                        id: ::std::string::String::from(#id),
                        r#type: #field_type,
                    }
                });

                bindings.push(quote! {
                    let #name = match ::core::iter::Iterator::next(&mut __config_values) {
                        ::core::option::Option::Some(
                            ::appporter_core::config::ConfigValue::#variant(__value),
                        ) => __value,
                        _ => ::appporter_core::error::ErrorCode::log(
                            ::appporter_core::error::Error::InvalidConfigValue,
                        )?,
                    };
                });

                names.push(name);
            }

            sections.push(quote! {
                ::appporter_core::config::Section {
                    id: #id,
                    fields: ::std::vec![#(#fields),*],
                }
            });
        }

        Ok(quote! {
            let (#(#names),*) = {
                let __config_values = ::appporter_core::config::request(
                    ::appporter_core::config::Config(::std::vec![#(#sections),*]),
                )?;
                let mut __config_values = ::core::iter::IntoIterator::into_iter(__config_values);
                #(#bindings)*
                (#(#names),*)
            };
        })
    }
}

impl Field {
    fn expand(&self) -> Result<(TokenStream2, Ident)> {
        let kind = &self.kind;
        let default = self.default.as_ref().map_or_else(
            || quote!(::core::option::Option::None),
            |default| quote!(::core::convert::Into::into(#default)),
        );

        let field_type = match kind.to_string().as_str() {
            "Text" | "Number" | "Boolean" | "Icon" | "ExecutableType" | "Scope" | "Path" => {
                self.reject_arguments()?;
                quote!(::appporter_core::config::FieldType::#kind { default: #default })
            }
            "Entry" => {
                let extensions = self.list("extensions");
                let entries = self
                    .argument("entries")
                    .and_then(|argument| argument.value.as_ref())
                    .map_or_else(
                        || quote!(::std::vec::Vec::new()),
                        |value| quote!(::core::convert::Into::into(#value)),
                    );
                quote!(::appporter_core::config::FieldType::Entry {
                    extensions: #extensions,
                    entries: #entries,
                    default: #default,
                })
            }
            "Select" => {
                let options = self.list("options");
                let select_type = if self.flag("multiple") {
                    quote!(::appporter_core::config::SelectType::Multiple)
                } else {
                    quote!(::appporter_core::config::SelectType::Single)
                };
                let expanded = self.flag("expanded");

                quote!(::appporter_core::config::FieldType::Select {
                    r#type: #select_type,
                    options: #options,
                    expanded: #expanded,
                    default: #default,
                })
            }
            _ => return Err(Error::new(kind.span(), "unknown config field type")),
        };

        Ok((field_type, kind.clone()))
    }

    fn argument(&self, name: &str) -> Option<&Argument> {
        self.arguments.iter().find(|argument| argument.name == name)
    }

    fn list(&self, name: &str) -> TokenStream2 {
        self.argument(name)
            .and_then(|argument| argument.values.as_ref())
            .map_or_else(
                || quote!(::std::vec::Vec::new()),
                |values| quote!(::std::vec![#(::core::convert::Into::into(#values)),*]),
            )
    }

    fn flag(&self, name: &str) -> bool {
        self.argument(name)
            .is_some_and(|argument| argument.values.is_none() && argument.value.is_none())
    }

    fn reject_arguments(&self) -> Result<()> {
        match self.arguments.first() {
            Some(argument) => Err(Error::new(
                argument.name.span(),
                "this config field type takes no arguments",
            )),
            None => Ok(()),
        }
    }
}
