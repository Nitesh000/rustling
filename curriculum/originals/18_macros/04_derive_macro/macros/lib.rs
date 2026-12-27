// derive_macro: Your own #[derive]
//
// A derive macro is a Rust function that runs inside the compiler. It gets the
// code of a type and returns more code. It needs a crate of its own (this one),
// and two crates that everybody uses: `syn` turns tokens into a tree that you
// can walk through, and `quote!` turns a template into tokens:
//
//     let name = &input.ident;                       // the name of the struct
//     quote! { impl Hello for #name { ... } }        // #name is filled in
//     quote! { #( print(#items); )* }                // once for each item
//
// The code goes into the crate of the user. So use full paths that work
// everywhere, such as `::derive_macro::PairError`.
//
// YOUR TASK: `#[derive(FromPairs)]` implements the trait in derive_macro.rs for
// structs with named fields. For this struct
//
//     struct Server { host: String, #[pairs(rename = "tcp-port")] port: u16 }
//
// it writes
//
//     impl ::derive_macro::FromPairs for Server {
//         fn from_pairs(...) -> ... {
//             Ok(Server {
//                 host: ::derive_macro::field(pairs, "host")?,
//                 port: ::derive_macro::field(pairs, "tcp-port")?,
//             })
//         }
//     }
//
// Generic structs work too: every type parameter has to implement
// `::std::str::FromStr`.
//
// Check it:  cargo run -- check derive_macro
// Stuck?     cargo run -- hint derive_macro

use proc_macro::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Field, Fields, parse_macro_input};

#[proc_macro_derive(FromPairs, attributes(pairs))]
pub fn derive_from_pairs(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand(input).unwrap_or_else(syn::Error::into_compile_error).into()
}

fn expand(input: DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let Data::Struct(syn::DataStruct { fields: Fields::Named(fields), .. }) = &input.data else {
        return Err(syn::Error::new_spanned(&input.ident, "FromPairs needs a struct with named fields"));
    };
    let _names = fields.named.iter().map(key).collect::<syn::Result<Vec<String>>>()?;
    // TODO
    Ok(quote! {})
}

/// The key of a field: its name, or the text in `#[pairs(rename = "...")]`.
fn key(field: &Field) -> syn::Result<String> {
    // TODO: look for the attribute
    Ok(field.ident.as_ref().expect("the field has a name").to_string())
}
