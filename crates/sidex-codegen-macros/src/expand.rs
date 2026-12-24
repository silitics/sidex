//! Translation of parsed templates into Rust code.

use proc_macro2::Ident;
use proc_macro2::Span;
use proc_macro2::TokenStream;
use quote::quote_spanned;

use crate::template::Fragment;
use crate::template::Iteration;
use crate::template::Layout;

/// Generates an expression for the `Code` that the fragments describe.
///
/// The generated code refers to the variables with the given span. Its own names
/// are hygienic, so that templates can use variables called `code`.
pub(crate) fn expand(fragments: &[Fragment], span: Span) -> TokenStream {
    let pushes = fragments.iter().map(|fragment| {
        match fragment {
            Fragment::Text(text) => quote_spanned!(Span::mixed_site()=> code.push_text(#text);),
            Fragment::Newline => quote_spanned!(Span::mixed_site()=> code.push_newline();),
            Fragment::Variable { name, column } => {
                let var = Ident::new(name, span);
                quote_spanned!(Span::mixed_site()=> code.push_code(#column, ::sidex_codegen::ToCode::to_code(&#var));)
            }
            Fragment::Iteration(iteration) => expand_iteration(iteration, span),
        }
    });
    quote_spanned!(Span::mixed_site()=> {
        let mut code = ::sidex_codegen::Code::new();
        #(#pushes)*
        code
    })
}

/// Generates the statement that appends an iteration to `code`.
fn expand_iteration(iteration: &Iteration, span: Span) -> TokenStream {
    let Iteration {
        body,
        separator,
        layout,
        column,
    } = iteration;
    let mut vars = Vec::new();
    collect_vars(body, &mut vars);
    let mut vars = vars.into_iter().map(|name| Ident::new(name, span));
    let Some(first) = vars.next() else {
        return syn::Error::new(span, "the iteration does not contain a variable")
            .to_compile_error();
    };
    let mut items =
        quote_spanned!(Span::mixed_site()=> ::std::iter::IntoIterator::into_iter(&#first));
    let mut pattern = quote_spanned!(Span::mixed_site()=> #first);
    for var in vars {
        items = quote_spanned!(Span::mixed_site()=> #items.zip(&#var));
        pattern = quote_spanned!(Span::mixed_site()=> (#pattern, #var));
    }
    let body = expand(body, span);
    let items = quote_spanned!(Span::mixed_site()=> #items.map(|#pattern| #body));
    match layout {
        Layout::Inline => {
            quote_spanned!(Span::mixed_site()=> code.push_inline(#separator, #items);)
        }
        Layout::Lines => {
            quote_spanned!(Span::mixed_site()=> code.push_lines(#column, #separator, #items);)
        }
        Layout::Block => {
            quote_spanned!(Span::mixed_site()=> code.push_block(#column, #separator, #items);)
        }
    }
}

/// Collects the distinct names of the variables in the order of their occurrence.
fn collect_vars<'t>(fragments: &'t [Fragment], vars: &mut Vec<&'t str>) {
    for fragment in fragments {
        match fragment {
            Fragment::Text(_) | Fragment::Newline => {}
            Fragment::Variable { name, .. } => {
                if !vars.contains(&name.as_str()) {
                    vars.push(name);
                }
            }
            Fragment::Iteration(iteration) => collect_vars(&iteration.body, vars),
        }
    }
}
