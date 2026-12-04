use proc_macro::TokenStream;
use quote::quote;

#[proc_macro]
pub fn run_days(input: TokenStream) -> TokenStream {
    let days: usize = input.to_string().parse().unwrap();

    let arms = (1..=days).map(|day| {
        let module = syn::Ident::new(
            &format!("day{:02}", day),
            proc_macro2::Span::call_site(),
        );

        quote! {
            #day => #module::run(),
        }
    });

    quote! {
        match day {
            #(#arms)*
            _ => panic!("Invalid day: {}", day),
        }
    }
    .into()
}