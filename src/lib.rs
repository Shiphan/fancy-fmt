use std::borrow::Cow;

use proc_macro::TokenStream;
use quote::{ToTokens, quote};
use syn::{parse::Parse, parse_macro_input, punctuated::Punctuated};

macro_rules! construct {
    ($x:tt) => {
        #[proc_macro]
        pub fn $x(item: TokenStream) -> TokenStream {
            match StdArguments::try_from(parse_macro_input!(item as Arguments)) {
                Ok(args) => quote! { ::std::$x!(#args) }.into(),
                Err(e) => e.to_compile_error().into(),
            }
        }
    };
    (write: $x:tt) => {
        #[proc_macro]
        pub fn $x(item: TokenStream) -> TokenStream {
            let WriteArguments(dst, args) = parse_macro_input!(item);
            match StdArguments::try_from(args) {
                Ok(args) => quote! { ::std::$x!(#dst, #args) }.into(),
                Err(e) => e.to_compile_error().into(),
            }
        }
    };
}

construct!(format);
construct!(write: write);
construct!(write: writeln);
construct!(print);
construct!(println);
construct!(eprint);
construct!(eprintln);
construct!(format_args);

struct WriteArguments(syn::Expr, Arguments);

impl Parse for WriteArguments {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let dst = input.parse()?;
        let _ = input.parse::<syn::token::Comma>()?;
        let arg = input.parse()?;
        Ok(Self(dst, arg))
    }
}

struct Arguments {
    format_string: syn::LitStr,
    parameters: Punctuated<Parameter, syn::token::Comma>,
}

impl Parse for Arguments {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let format_string = input.parse()?;
        let parameters = if input.is_empty() {
            Punctuated::new()
        } else {
            let _ = input.parse::<syn::token::Comma>()?;
            Punctuated::parse_terminated(input)?
        };

        Ok(Self {
            format_string,
            parameters,
        })
    }
}

enum Parameter {
    Anonymous(syn::Expr),
    Named(syn::Ident, syn::Expr),
}

impl Parse for Parameter {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        Ok(if input.peek2(syn::token::Eq) {
            let ident = input.parse()?;
            let _ = input.parse::<syn::token::Eq>()?;
            let expr = input.parse()?;
            Parameter::Named(ident, expr)
        } else {
            Parameter::Anonymous(input.parse()?)
        })
    }
}

impl ToTokens for Parameter {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.extend(match self {
            Self::Anonymous(expr) => quote! { #expr },
            Self::Named(name, expr) => quote! { #name = #expr },
        })
    }
}

struct StdArguments {
    format_string: syn::LitStr,
    parameters: Vec<Parameter>,
}

impl TryFrom<Arguments> for StdArguments {
    type Error = syn::Error;

    fn try_from(value: Arguments) -> Result<Self, Self::Error> {
        let anonymous_parameters_count = value
            .parameters
            .iter()
            .filter(|x| matches!(x, Parameter::Anonymous(..)))
            .count();
        let format_string = value.format_string.value();
        let mut parameters = value.parameters.into_iter().peekable();

        let mut format_string_parts = vec![];
        let mut std_parameters = vec![];

        let mut index_map = vec![];
        let mut index = 0;
        let mut start = 0;
        let mut cursor = 0;

        loop {
            let remain = &format_string[cursor..];
            let Some(token_start) = remain.find('{').map(|x| x + 1) else {
                format_string_parts.push(FormatStringPart::Str(&format_string[start..]));
                break;
            };

            let remain = &remain[token_start..];
            if remain.starts_with('{') {
                cursor += token_start + 1;
                continue;
            }

            // empty argument
            if remain.starts_with(':') || remain.trim_start().starts_with('}') {
                while let Some(parameter) = parameters.next() {
                    match parameter {
                        Parameter::Anonymous(..) => {
                            std_parameters.push(parameter);
                            break;
                        }
                        Parameter::Named(..) => {
                            std_parameters.push(parameter);
                        }
                    }
                }

                index_map.push(index);
                index += 1;
                cursor += token_start;
                continue;
            }

            let Some(token_end) = remain.find([':', '}']) else {
                format_string_parts.push(FormatStringPart::Str(&format_string[start..]));
                break;
            };
            let token = &remain[..token_end];

            // argument is a usize
            if let Ok(i) = token.parse() {
                format_string_parts.push(FormatStringPart::Str(
                    &format_string[start..cursor + token_start],
                ));
                format_string_parts.push(FormatStringPart::Int(i));
                start += token_start + token_end;
                cursor = start;
                continue;
            }

            // argument is an identifier
            if syn::parse_str::<syn::Ident>(token).is_ok() {
                cursor += token_start;
                continue;
            }

            // argument is expr and not identifier, move pexr to parameter */
            let (expr, token_end) = parse_expr(remain)?;
            format_string_parts.push(FormatStringPart::Str(
                &format_string[start..cursor + token_start],
            ));

            while let Some(parameter) = parameters.next_if(|x| matches!(x, Parameter::Named(..))) {
                std_parameters.push(parameter);
            }
            std_parameters.push(Parameter::Anonymous(expr));

            index += 1;
            start += token_start + token_end;
            cursor = start;
        }

        while let Some(parameter) = parameters.next() {
            if matches!(parameter, Parameter::Anonymous(..)) {
                index_map.push(index);
                index += 1;
            }
            std_parameters.push(parameter);
        }

        let full_index_delta = index - anonymous_parameters_count;
        for part in &mut format_string_parts {
            if let FormatStringPart::Int(i) = part {
                if let Some(new_index) = index_map.get(*i) {
                    *i = *new_index;
                } else {
                    *i += full_index_delta;
                }
            }
        }

        let format_string = format_string_parts
                    .into_iter()
                    .map(|x| match x {
                        FormatStringPart::Str(x) => Cow::from(x),
                        FormatStringPart::Int(x) => Cow::from(x.to_string()),
                    })
                    .collect::<String>() ;
        // panic!("format_string: {}", format_string);

        Ok(Self {
            format_string: syn::LitStr::new(
                &format_string,
                value.format_string.span(),
            ),
            parameters: std_parameters,
        })
    }
}

impl Parse for StdArguments {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        Self::try_from(input.parse::<Arguments>()?)
    }
}

impl ToTokens for StdArguments {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        let Self {
            format_string,
            parameters,
        } = self;
        tokens.extend(quote! { #format_string #( , #parameters )* });
    }
}

enum FormatStringPart<'a> {
    Str(&'a str),
    Int(usize),
}

fn parse_expr(s: &str) -> syn::Result<(syn::Expr, usize)> {
    match syn::parse_str(s) {
        Ok(expr) => Ok((expr, s.len())),
        Err(err) => {
            if s.len() == 0 {
                Err(err)
            } else {
                parse_expr(&s[..s.len() - 1]).map_err(|_| err)
            }
        }
    }
}
