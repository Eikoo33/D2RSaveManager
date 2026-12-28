//! Attribute that gives a test its type: `#[tag(unit)]`, above `#[test]` or `#[tokio::test]`.

use proc_macro::{Ident, TokenStream, TokenTree};

/// Ends the compiled name of the function with its type: `#[tag(unit)] fn reads()` becomes
/// `reads__unit`, so that `cargo test __unit` runs the tests of one type. The types allowed are
/// checked by the `tags` gate of `cargo xtask verify`.
#[proc_macro_attribute]
pub fn tag(test_type: TokenStream, function: TokenStream) -> TokenStream {
    let mut previous = String::new();
    let renamed = function.into_iter().map(|token| {
        let text = token.to_string();
        if std::mem::replace(&mut previous, text) == "fn" {
            let name = format!("{token}__{test_type}");
            TokenTree::from(Ident::new(&name, token.span()))
        } else {
            token
        }
    });
    let allow: TokenStream = "#[allow(non_snake_case)]".parse().unwrap();
    allow.into_iter().chain(renamed).collect()
}
