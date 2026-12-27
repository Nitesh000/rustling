// attribute_macro: Wrapping a function
//
// `#[tokio::main]`, `#[test]` and the routes of some web frameworks are
// attribute macros. A derive macro only adds code. An attribute macro gets the
// item and REPLACES it. What you don't return is gone, so take care of the
// visibility, the other attributes and the generics.
//
// It has two inputs: the text in the brackets, and the item below.
//
//     #[retry(3)]                  <- args: `3`
//     fn download() -> ...         <- item: the whole function
//
// A safe way to change a function: parse it as `ItemFn`, replace only its
// `block`, and return the rest untouched. `syn::parse_quote!` works like
// `quote!`, but gives you a piece of the tree instead of tokens.
//
// YOUR TASK: `#[retry(n)]` is for functions that return a `Result`. It runs the
// body until it returns `Ok`, at most `n` times, and returns the last result.
// Think of this: a `return` or a `?` in the body leaves only the current try,
// not the whole function.
//
// Check it:  cargo run -- check attribute_macro
// Stuck?     cargo run -- hint attribute_macro

use proc_macro::TokenStream;
use quote::quote;
use syn::{ItemFn, LitInt, parse_macro_input};

#[proc_macro_attribute]
pub fn retry(args: TokenStream, item: TokenStream) -> TokenStream {
    let _times = parse_macro_input!(args as LitInt);
    let function = parse_macro_input!(item as ItemFn);
    // TODO: replace `function.block`
    quote! { #function }.into()
}
