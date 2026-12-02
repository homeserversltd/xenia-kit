//! Literal constructors use the same lint implementation as runtime rendering.
#![allow(dead_code)]
#[path = "../../src/explain.rs"]
mod explain;

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse::{Parse, ParseStream}, parse_macro_input, Ident, LitStr, Token};

struct Parts {
    label: LitStr,
    what: LitStr,
    seconds: Vec<(Ident, LitStr)>,
}
impl Parse for Parts {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let label = input.parse()?;
        input.parse::<Token![,]>()?;
        let what = input.parse()?;
        let mut seconds = Vec::new();
        while !input.is_empty() {
            input.parse::<Token![,]>()?;
            if input.is_empty() { break; }
            let kind = input.parse()?;
            input.parse::<Token![,]>()?;
            seconds.push((kind, input.parse()?));
        }
        if seconds.is_empty() { return Err(input.error("a second part is required")); }
        Ok(Self { label, what, seconds })
    }
}
fn dot_or_line(input: TokenStream, dot: bool) -> TokenStream {
    let p = parse_macro_input!(input as Parts);
    if !dot && p.seconds.len() != 1 {
        return syn::Error::new(p.label.span(), "line takes exactly one second part").into_compile_error().into();
    }
    let kind = if dot { explain::Kind::Dot } else { explain::Kind::Line };
    let label = p.label.value();
    let what = p.what.value();
    let strings: Vec<String> = p.seconds.iter().map(|(_, s)| s.value()).collect();
    let mut parts = vec![(explain::Part::What, what.as_str())];
    for ((name, _), text) in p.seconds.iter().zip(strings.iter()) {
        let part = match name.to_string().as_str() {
            "Does" => explain::Part::Does,
            "Put" => explain::Part::Put,
            "Limit" => explain::Part::Limit,
            _ => return syn::Error::new(name.span(), "expected Does, Put or Limit").into_compile_error().into(),
        };
        parts.push((part, text.as_str()));
    }
    if let Err(v) = explain::lint_parts(kind, Some(&label), &parts) {
        return syn::Error::new(p.what.span(), v.to_string()).into_compile_error().into();
    }
    let label = p.label;
    let what = p.what;
    let mut seconds = p.seconds.iter();
    let (first_kind, first_text) = seconds.next().unwrap();
    let rest = seconds.map(|(k, t)| quote! { .and(::xenia_kit::explain::Second::#k(#t)) });
    if dot {
        quote! { ::xenia_kit::explain::Dot::new(#label, #what, ::xenia_kit::explain::Second::#first_kind(#first_text)) #(#rest)* }.into()
    } else {
        quote! { ::xenia_kit::explain::Line::new(#label, #what, ::xenia_kit::explain::Second::#first_kind(#first_text)) }.into()
    }
}

struct Pair { first: LitStr, second: LitStr, third: Option<LitStr> }
impl Parse for Pair {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let first = input.parse()?;
        input.parse::<Token![,]>()?;
        let second = input.parse()?;
        let third = if input.is_empty() { None } else {
            input.parse::<Token![,]>()?;
            if input.is_empty() { None } else { Some(input.parse()?) }
        };
        if !input.is_empty() { input.parse::<Token![,]>()?; }
        if !input.is_empty() { return Err(input.error("unexpected additional literal")); }
        Ok(Self { first, second, third })
    }
}
fn refusal_or_empty(input: TokenStream, refusal: bool) -> TokenStream {
    let p = parse_macro_input!(input as Pair);
    if !refusal && p.third.is_some() {
        return syn::Error::new(p.first.span(), "empty takes exactly two parts").into_compile_error().into();
    }
    let first = p.first.value();
    let second = p.second.value();
    let third = p.third.as_ref().map(LitStr::value);
    let mut parts = vec![(explain::Part::What, first.as_str())];
    if let Some(ref why) = third { parts.push((explain::Part::Why, why)); }
    parts.push((if refusal { explain::Part::Next } else { explain::Part::How }, second.as_str()));
    let kind = if refusal { explain::Kind::Refusal } else { explain::Kind::Empty };
    if let Err(v) = explain::lint_parts(kind, None, &parts) {
        return syn::Error::new(p.first.span(), v.to_string()).into_compile_error().into();
    }
    let a = p.first; let b = p.second;
    if refusal {
        let why = p.third.map(|v| quote! { .because(#v) });
        quote! { ::xenia_kit::explain::Refusal::new(#a, #b) #why }.into()
    } else { quote! { ::xenia_kit::explain::Empty::new(#a, #b) }.into() }
}

struct CardParts { part: LitStr, content: Parts }
impl Parse for CardParts {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let part = input.parse()?;
        input.parse::<Token![,]>()?;
        Ok(Self { part, content: input.parse()? })
    }
}

#[proc_macro]
pub fn explain_card(input: TokenStream) -> TokenStream {
    let CardParts { part, content: p } = parse_macro_input!(input as CardParts);
    let label = p.label.value();
    let what = p.what.value();
    let strings: Vec<String> = p.seconds.iter().map(|(_, text)| text.value()).collect();
    let mut parts = vec![(explain::Part::What, what.as_str())];
    for ((name, _), text) in p.seconds.iter().zip(strings.iter()) {
        let kind = match name.to_string().as_str() {
            "Does" => explain::Part::Does,
            "Put" => explain::Part::Put,
            "Limit" => explain::Part::Limit,
            _ => return syn::Error::new(name.span(), "expected Does, Put or Limit").into_compile_error().into(),
        };
        parts.push((kind, text));
    }
    if let Err(v) = explain::lint_parts(explain::Kind::Card, Some(&label), &parts) {
        return syn::Error::new(p.what.span(), v.to_string()).into_compile_error().into();
    }
    if part.value().trim().is_empty() {
        return syn::Error::new(part.span(), "explain card part must not be empty").into_compile_error().into();
    }
    let title = p.label;
    let what = p.what;
    let mut seconds = p.seconds.iter();
    let (first_kind, first_text) = seconds.next().unwrap();
    let rest = seconds.map(|(kind, text)| quote! { .and(::xenia_kit::explain::Second::#kind(#text)) });
    quote! { ::xenia_kit::explain::Card::new(#part, #title, #what, ::xenia_kit::explain::Second::#first_kind(#first_text)) #(#rest)* }.into()
}

#[proc_macro] pub fn explain_dot(input: TokenStream) -> TokenStream { dot_or_line(input, true) }
#[proc_macro] pub fn explain_line(input: TokenStream) -> TokenStream { dot_or_line(input, false) }
#[proc_macro] pub fn explain_refusal(input: TokenStream) -> TokenStream { refusal_or_empty(input, true) }
#[proc_macro] pub fn explain_empty(input: TokenStream) -> TokenStream { refusal_or_empty(input, false) }
