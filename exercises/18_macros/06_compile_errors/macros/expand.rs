// compile_errors: Errors that help
//
// If a macro panics, its user sees "proc-macro derive panicked" and a red line
// under the whole derive. No hint of what is wrong, or where. A `syn::Error`
// has a message AND a place:
//
//     syn::Error::new_spanned(&field.ty, "this type is not supported")
//
// The compiler then underlines exactly the tokens that you passed in. Inside of
// `parse_nested_meta`, `meta.error("...")` points at the current option.
//
// People don't want to repair one mistake just to see the next. So collect the
// errors and report all of them: `first.combine(second)`.
//
// YOUR TASK: `#[derive(Getters)]` works for correct code. Replace the panics by
// errors that point at the right place:
//
//     an enum or a union       at its name       Getters works only for structs
//     a struct without names   at its fields     Getters needs named fields
//       for its fields
//     #[getter(skpi)]          at `skpi`         unknown option, expected `skip`
//                                                or `rename`
//     #[getter(rename = "1st")]  at `"1st"`      this is not a valid name for a
//                                                method
//
// If several fields have mistakes, report every field, in order.
//
// Check it:  cargo run -- check compile_errors
// Stuck?     cargo run -- hint compile_errors

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Field, Fields, Ident, LitStr};

pub fn expand(input: DeriveInput) -> syn::Result<TokenStream> {
    let Data::Struct(data) = &input.data else {
        panic!("not a struct");
    };
    let Fields::Named(fields) = &data.fields else {
        panic!("no named fields");
    };
    let methods: Vec<TokenStream> = fields.named.iter().map(|f| getter(f).unwrap()).collect();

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
                method = Ident::new(&text.value(), text.span());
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
