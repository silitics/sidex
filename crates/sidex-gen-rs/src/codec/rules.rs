//! Lowering of `#[validate(...)]` attributes to the rules of a shape.

use proc_macro2::Literal;
use proc_macro2::TokenStream;
use quote::quote;
use sidex_attrs_validate as validate_attrs;
use sidex_attrs_validate::Rule;
use sidex_gen::diagnostics::Result;
use sidex_gen::ir;
use sidex_validate_expr::CmpOp;
use sidex_validate_expr::Expr;
use sidex_validate_expr::Operand;

/// Generates the `with_rules` builder call for a definition or field, which is
/// empty if the item has no rules.
pub(crate) fn builder(typed_attrs: &ir::TypedAttrs) -> Result<TokenStream> {
    let rules = validate_attrs::rules(typed_attrs)?;
    if rules.is_empty() {
        return Ok(TokenStream::new());
    }
    let rules = rules.iter().map(rule).collect::<Result<Vec<_>>>()?;
    Ok(quote! { .with_rules(&[#(#rules),*]) })
}

/// Generates a validation rule.
fn rule(rule: &Rule) -> Result<TokenStream> {
    let parsed = rule.parse()?;
    let expr = lower_expr(&parsed);
    let source = parsed.to_string();
    let message = rule
        .message
        .as_ref()
        .map(|message| quote! { .with_message(#message) });
    let code = rule.code.as_ref().map(|code| quote! { .with_code(#code) });
    Ok(quote! { ::sidex::validation::Rule::new(#source, #expr) #message #code })
}

fn lower_expr(expr: &Expr) -> TokenStream {
    match expr {
        Expr::Compare { operands, ops } => {
            let operands = operands.iter().map(lower_operand);
            let ops = ops.iter().map(|op| {
                match op {
                    CmpOp::Lt => quote! { ::sidex::validation::CmpOp::Lt },
                    CmpOp::Le => quote! { ::sidex::validation::CmpOp::Le },
                    CmpOp::Eq => quote! { ::sidex::validation::CmpOp::Eq },
                    CmpOp::Ne => quote! { ::sidex::validation::CmpOp::Ne },
                    CmpOp::Ge => quote! { ::sidex::validation::CmpOp::Ge },
                    CmpOp::Gt => quote! { ::sidex::validation::CmpOp::Gt },
                }
            });
            quote! {
                ::sidex::validation::Expr::Compare {
                    operands: &[#(#operands),*],
                    ops: &[#(#ops),*],
                }
            }
        }
        Expr::Matches { operand, pattern } => {
            let operand = lower_operand(operand);
            quote! {
                ::sidex::validation::Expr::Matches { operand: #operand, pattern: #pattern }
            }
        }
    }
}

fn lower_operand(operand: &Operand) -> TokenStream {
    match operand {
        Operand::Value => quote! { ::sidex::validation::Operand::Value },
        Operand::Member(path) => quote! { ::sidex::validation::Operand::Member(&[#(#path),*]) },
        Operand::String(value) => quote! { ::sidex::validation::Operand::String(#value) },
        Operand::Number(number) => {
            if let Ok(value) = number.parse() {
                let value = Literal::i128_suffixed(value);
                quote! { ::sidex::validation::Operand::Int(#value) }
            } else {
                let value = number.parse().expect("the parser only accepts numbers");
                let value = Literal::f64_suffixed(value);
                quote! { ::sidex::validation::Operand::Float(#value) }
            }
        }
    }
}
