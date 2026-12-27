// derive_macro: Your own #[derive] (one possible solution)

use proc_macro::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Field, Fields, LitStr, parse_macro_input, parse_quote};

#[proc_macro_derive(FromPairs, attributes(pairs))]
pub fn derive_from_pairs(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand(input).unwrap_or_else(syn::Error::into_compile_error).into()
}

fn expand(mut input: DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let Data::Struct(syn::DataStruct { fields: Fields::Named(fields), .. }) = &input.data else {
        return Err(syn::Error::new_spanned(&input.ident, "FromPairs needs a struct with named fields"));
    };
    let names = fields.named.iter().map(|field| &field.ident);
    let keys = fields.named.iter().map(key).collect::<syn::Result<Vec<String>>>()?;
    // The template is filled in here, while `names` still borrows from `input`.
    let values = quote! { #( #names: ::derive_macro::field(pairs, #keys)?, )* };

    for param in input.generics.type_params_mut() {
        param.bounds.push(parse_quote!(::std::str::FromStr));
    }
    let name = &input.ident;
    // `impl<T: PartialOrd + FromStr> ... for Range<T>`: the parameters look
    // different in these two places. `split_for_impl` takes care of that.
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    Ok(quote! {
        impl #impl_generics ::derive_macro::FromPairs for #name #ty_generics #where_clause {
            fn from_pairs(
                pairs: &::std::collections::HashMap<::std::string::String, ::std::string::String>,
            ) -> ::std::result::Result<Self, ::derive_macro::PairError> {
                ::std::result::Result::Ok(Self { #values })
            }
        }
    })
}

/// The key of a field: its name, or the text in `#[pairs(rename = "...")]`.
fn key(field: &Field) -> syn::Result<String> {
    let mut key = field.ident.as_ref().expect("the field has a name").to_string();
    // A field also carries the attributes of others, and its doc comments.
    for attr in field.attrs.iter().filter(|attr| attr.path().is_ident("pairs")) {
        attr.parse_nested_meta(|meta| {
            if !meta.path.is_ident("rename") {
                return Err(meta.error("unknown option, expected `rename`"));
            }
            key = meta.value()?.parse::<LitStr>()?.value();
            Ok(())
        })?;
    }
    Ok(key)
}
