//! `#[component]`: a component's constructor and setters from its struct.

use proc_macro::TokenStream;
use proc_macro2::TokenStream as Tokens;
use quote::{format_ident, quote};
use syn::{Data, DeriveInput, Expr, Fields, GenericArgument, LitStr, PathArguments, Type};

/// Writes `new`, the setters and `Attributes` for a component struct.
///
/// The struct takes `new = "doc"` and, for a form field, `field`, which adds `frame` and
/// its setters. A field takes `#[required]` (a parameter of `new`), `#[set]` (a setter
/// of its type, or of the inner type of an `Option`), `#[flag]` (a setter that takes
/// nothing) or `#[start(value)]`. The field's doc is the setter's.
#[proc_macro_attribute]
pub fn component(args: TokenStream, item: TokenStream) -> TokenStream {
    let mut new_doc = None;
    let mut field = false;
    let parser = syn::meta::parser(|meta| {
        if meta.path.is_ident("new") {
            new_doc = Some(meta.value()?.parse::<LitStr>()?);
        } else if meta.path.is_ident("field") {
            field = true;
        } else {
            return Err(meta.error("expected `new` or `field`"));
        }
        Ok(())
    });
    syn::parse_macro_input!(args with parser);
    let input = syn::parse_macro_input!(item as DeriveInput);
    expand(input, new_doc, field)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

fn expand(mut input: DeriveInput, new_doc: Option<LitStr>, frame: bool) -> syn::Result<Tokens> {
    let Data::Struct(data) = &mut input.data else {
        return Err(syn::Error::new_spanned(&input.ident, "expected a struct"));
    };
    let Fields::Named(fields) = &mut data.fields else {
        return Err(syn::Error::new_spanned(
            &input.ident,
            "expected named fields",
        ));
    };
    let mut params = Vec::new();
    let mut values = Vec::new();
    let mut setters = Vec::new();
    let mut attributes = false;
    for f in &mut fields.named {
        let Some(name) = f.ident.clone() else {
            continue;
        };
        let ty = f.ty.clone();
        let docs: Vec<_> = f
            .attrs
            .iter()
            .filter(|a| a.path().is_ident("doc"))
            .cloned()
            .collect();
        let mut required = false;
        let mut start = None;
        for attr in &f.attrs {
            if attr.path().is_ident("required") {
                required = true;
            } else if attr.path().is_ident("start") {
                start = Some(attr.parse_args::<Expr>()?);
            } else if attr.path().is_ident("flag") {
                setters.push(quote! {
                    #(#docs)*
                    pub fn #name(mut self) -> Self {
                        self.#name = true;
                        self
                    }
                });
            } else if attr.path().is_ident("set") {
                let (param, value) = match inner(&ty) {
                    Some(inner) => (inner.clone(), quote!(::core::option::Option::Some(#name))),
                    None => (ty.clone(), quote!(#name)),
                };
                setters.push(quote! {
                    #(#docs)*
                    pub fn #name(mut self, #name: #param) -> Self {
                        self.#name = #value;
                        self
                    }
                });
            }
        }
        f.attrs.retain(|a| {
            !["required", "start", "flag", "set", "doc"]
                .iter()
                .any(|own| a.path().is_ident(own))
        });
        attributes |= name == "attrs";
        if required {
            params.push(quote!(#name: #ty));
            values.push(quote!(#name));
        } else if frame && name == "frame" {
            let label = format_ident!("label");
            params.push(quote!(#label: ::chadcn::Label<'a>));
            params.push(quote!(name: &'a str));
            values.push(quote!(frame: Frame::new(label, name)));
        } else if let Some(start) = start {
            values.push(quote!(#name: #start));
        } else {
            values.push(quote!(#name: ::core::default::Default::default()));
        }
    }
    if frame {
        setters.push(field_setters());
    }
    let ident = &input.ident;
    let (generics, types, bounds) = input.generics.split_for_impl();
    let attributes = attributes.then(|| {
        quote! {
            impl #generics ::chadcn::Attributes for #ident #types #bounds {
                fn attrs_mut(&mut self) -> &mut ::chadcn::Attrs {
                    &mut self.attrs
                }
            }
        }
    });
    Ok(quote! {
        #input

        impl #generics #ident #types #bounds {
            #[doc = #new_doc]
            pub fn new(#(#params),*) -> Self {
                Self { #(#values),* }
            }

            #(#setters)*
        }

        #attributes
    })
}

/// `T` of an `Option<T>`.
fn inner(ty: &Type) -> Option<&Type> {
    let Type::Path(path) = ty else { return None };
    let last = path.path.segments.last()?;
    if last.ident != "Option" {
        return None;
    }
    let PathArguments::AngleBracketed(args) = &last.arguments else {
        return None;
    };
    match args.args.first()? {
        GenericArgument::Type(ty) => Some(ty),
        _ => None,
    }
}

fn field_setters() -> Tokens {
    quote! {
        /// The control's id, when the name is not unique on the page.
        pub fn id(mut self, id: &'a str) -> Self {
            self.frame.id = Some(id);
            self
        }

        /// Muted text under the control.
        pub fn help(mut self, help: &'a str) -> Self {
            self.frame.help = Some(help);
            self
        }

        /// The error the server found; `None` when the value is fine.
        pub fn error(mut self, error: impl Into<Option<&'a str>>) -> Self {
            self.frame.error = error.into();
            self
        }

        /// The form cannot be sent without it.
        pub fn required(mut self) -> Self {
            self.frame.required = true;
            self
        }

        /// Cannot be changed and is not sent.
        pub fn disabled(mut self, disabled: bool) -> Self {
            self.frame.disabled = disabled;
            self
        }
    }
}
