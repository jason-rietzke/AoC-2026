//! `#[timed]` – wraps a function body in an `aoc::span`, so every call of the
//! function shows up in the timing tree of the day it runs in.
//!
//! Implemented without `syn`/`quote` to keep compile times minimal: the body of
//! a function is always the last token tree of the item, so we just wrap it.

use proc_macro::{Delimiter, Group, Span, TokenStream, TokenTree};

/// Measure every call of the annotated function.
///
/// ```ignore
/// #[aoc::timed]               // label = function name
/// fn parse(input: &str) -> Grid { .. }
///
/// #[aoc::timed("Grid::new")]  // custom label
/// fn new(..) -> Self { .. }
/// ```
#[proc_macro_attribute]
pub fn timed(attr: TokenStream, item: TokenStream) -> TokenStream {
    let mut tokens: Vec<TokenTree> = item.into_iter().collect();

    let label = match label(attr, &tokens) {
        Ok(label) => label,
        Err(msg) => return compile_error(&msg),
    };

    let body = match tokens.pop() {
        Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Brace => g,
        _ => return compile_error("#[timed] can only be applied to functions with a body"),
    };

    let mut new_body: TokenStream = format!("let __aoc_span_guard = ::aoc::span({label});")
        .parse()
        .expect("valid guard tokens");
    let mut inner = Group::new(Delimiter::Brace, body.stream());
    inner.set_span(body.span());
    new_body.extend([TokenTree::Group(inner)]);

    let mut outer = Group::new(Delimiter::Brace, new_body);
    outer.set_span(body.span());
    tokens.push(TokenTree::Group(outer));
    tokens.into_iter().collect()
}

/// Returns the label as a Rust string literal (including quotes).
fn label(attr: TokenStream, item: &[TokenTree]) -> Result<String, String> {
    let attr: Vec<TokenTree> = attr.into_iter().collect();
    match attr.as_slice() {
        [] => {}
        [TokenTree::Literal(lit)] if lit.to_string().starts_with('"') => {
            return Ok(lit.to_string());
        }
        _ => return Err("#[timed] expects no arguments or a single string literal".into()),
    }
    item.windows(2)
        .find_map(|w| match (&w[0], &w[1]) {
            (TokenTree::Ident(kw), TokenTree::Ident(name)) if kw.to_string() == "fn" => {
                let name = name.to_string();
                Some(format!("{:?}", name.strip_prefix("r#").unwrap_or(&name)))
            }
            _ => None,
        })
        .ok_or_else(|| "#[timed] can only be applied to functions".into())
}

fn compile_error(msg: &str) -> TokenStream {
    let ts: TokenStream = format!("::core::compile_error!({msg:?});").parse().unwrap();
    ts.into_iter()
        .map(|mut t| {
            t.set_span(Span::call_site());
            t
        })
        .collect()
}
