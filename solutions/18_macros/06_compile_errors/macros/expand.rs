// compile_errors: Errors that help (one possible solution)

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Error, Field, Fields, Ident, LitStr};

pub fn expand(input: DeriveInput) -> syn::Result<TokenStream> {
    let Data::Struct(data) = &input.data else {
        return Err(Error::new_spanned(&input.ident, "Getters works only for structs"));
    };
    let Fields::Named(fields) = &data.fields else {
        return Err(Error::new_spanned(&data.fields, "Getters needs named fields"));
    };

    // `collect::<syn::Result<Vec<_>>>()` would stop at the first error.
    let mut methods = Vec::new();
    let mut errors: Option<Error> = None;
    for field in &fields.named {
        match (getter(field), &mut errors) {
            (Ok(method), _) => methods.push(method),
            (Err(err), Some(all)) => all.combine(err),
            (Err(err), None) => errors = Some(err),
        }
    }
    if let Some(all) = errors {
        return Err(all);
    }

    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    Ok(quote! {
        impl #impl_generics #name #ty_generics #where_clause {
            #(#methods)*
        }
    })
}

/// The method for one field, or nothing if the field is skipped.
fn getter(field: &Field) -> syn::Result<TokenStream> {
    let name = field.ident.as_ref().expect("the field has a name");
    let mut method = name.clone();
    let mut skip = false;
    for attr in field.attrs.iter().filter(|attr| attr.path().is_ident("getter")) {
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("skip") {
                skip = true;
            } else if meta.path.is_ident("rename") {
                let text: LitStr = meta.value()?.parse()?;
                // `Ident::new` panics if the text is not a name. Parsing returns an
                // error, and it also refuses keywords such as `fn`.
                method = text.parse::<Ident>().map_err(|_| {
                    Error::new_spanned(&text, "this is not a valid name for a method")
                })?;
            } else {
                return Err(meta.error("unknown option, expected `skip` or `rename`"));
            }
            Ok(())
        })?;
    }
    if skip {
        return Ok(quote! {});
    }
    let ty = &field.ty;
    Ok(quote! {
        pub fn #method(&self) -> &#ty {
            &self.#name
        }
    })
}
