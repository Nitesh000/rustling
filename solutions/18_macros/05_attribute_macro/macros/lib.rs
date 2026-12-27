// attribute_macro: Wrapping a function (one possible solution)

use proc_macro::TokenStream;
use quote::quote;
use syn::{ItemFn, LitInt, parse_macro_input, parse_quote};

#[proc_macro_attribute]
pub fn retry(args: TokenStream, item: TokenStream) -> TokenStream {
    let times = parse_macro_input!(args as LitInt);
    let mut function = parse_macro_input!(item as ItemFn);
    let body = &function.block;
    let output = &function.sig.output;

    // The body becomes a closure, so `return` and `?` leave only the closure.
    // It gets the return type of the function, because `?` needs to know it.
    //
    // `mut` is for bodies that change something. For the others it would cause
    // a warning in the code of the user, who can't do anything about it.
    function.block = parse_quote! {{
        #[allow(unused_mut)]
        let mut attempt = || #output #body;
        for _ in 1..#times {
            let result = attempt();
            if result.is_ok() {
                return result;
            }
        }
        attempt()
    }};
    // Everything else, such as attributes and generics, stays as it was.
    quote! { #function }.into()
}
