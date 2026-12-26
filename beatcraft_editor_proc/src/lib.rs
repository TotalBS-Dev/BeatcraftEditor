use proc_macro2::{Delimiter, Ident, TokenStream, TokenTree};
use quote::{quote, ToTokens, TokenStreamExt};
use syn::parse::{Parse, ParseStream};
use syn::{parse_macro_input, parse_quote, LitStr, parenthesized, Attribute};

struct When {
    ts: TokenStream,
}

impl Parse for When {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        input.step(|cursor| {
            let mut out = TokenStream::new();
            let mut rest = *cursor;
            while let Some((tt, next)) = rest.token_tree() {
                match tt {
                    TokenTree::Literal(l) => out.append_all(quote! { crate::keymaps::ctx(#l) }),
                    TokenTree::Ident(i) => {
                        if i == "always" {
                            out.append_all(quote! { crate::keymaps::ALWAYS })
                        } else {
                            let s = i.to_string();
                            out.append_all(quote! { crate::keymaps::ctx(#s) })
                        }
                    }
                    TokenTree::Group(g) => {
                        let body = g.stream();
                        let w: When = parse_quote!(#body);
                        let body = w.ts;
                        let w = match g.delimiter() {
                            Delimiter::Parenthesis => quote!( (#body) ),
                            Delimiter::Brace => quote!( {#body} ),
                            Delimiter::Bracket => quote!( [#body] ),
                            Delimiter::None => quote!(#body),
                        };
                        out.append_all(w);
                    }
                    _ => out.append(tt),
                }
                rest = next;
            }
            Ok((Self { ts: out }, rest))
        })
    }
}

/// Usage:
/// ```ignore
/// when![A & B & !C]
/// ```
#[proc_macro]
pub fn when(ts: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let w = parse_macro_input!(ts as When);

    w.ts.into()
}

struct Key {
    attrs: Vec<Attribute>,
    struct_name: Ident,
    name: LitStr,
}

impl Parse for Key {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let attrs = input.call(Attribute::parse_outer)?;
        let struct_name = input.parse()?;
        let par;
        parenthesized!(par in input);
        let name = par.parse()?;

        Ok(Key { attrs, struct_name, name })
    }
}

impl ToTokens for Key {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let attrs = &self.attrs;
        let st = &self.struct_name;
        let name = self.name.value();
        let fluent_name = format!("key-{}", self.name.value());
        tokens.append_all(quote! {
            #(#attrs)*
            pub struct #st;
            impl crate::keymaps::keybind::NamedKey for #st {
                fn name(&self) -> &'static str {
                    #name
                }
                fn translation_key(&self) -> &'static str {
                    #fluent_name
                }
            }
            ::inventory::submit! {
                crate::keymaps::keybind::KeyRegistration {
                    register: |system| system.register_keybind(#st),
                }
            }
        })
    }
}

/// Usage:
/// ```ignore
/// new_key! { MyKey("name") }
/// ```
#[proc_macro]
pub fn new_key(ts: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let key: Key = parse_macro_input!(ts);

    quote! { #key }.into()
}
