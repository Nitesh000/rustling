// This file is finished. Your work is in expand.rs.

mod expand;

/// Writes a method for each field that returns a reference to it.
///
/// `#[getter(skip)]` leaves a field out, `#[getter(rename = "...")]` changes the
/// name of the method.
#[proc_macro_derive(Getters, attributes(getter))]
pub fn derive_getters(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = syn::parse_macro_input!(input as syn::DeriveInput);
    // `into_compile_error` turns each error into a `compile_error!("...")` that
    // the compiler shows at the right place.
    expand::expand(input).unwrap_or_else(syn::Error::into_compile_error).into()
}
