use proc_macro::TokenStream;

#[proc_macro]
pub fn zero(_: TokenStream) -> TokenStream {
    "0".parse().unwrap()
}
