//! Lowering of `#[validate(...)]` attributes to the rules of a shape.

use proc_macro2::Literal;
use proc_macro2::TokenStream;
use quote::quote;
use sidex_attrs_validate as validate_attrs;
use sidex_attrs_validate::Rule;
use sidex_gen::diagnostics::Result;
use sidex_gen::ir;
use sidex_validate_expr as expr;
use sidex_validate_expr::CmpOp;
use sidex_validate_expr::Expr;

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
    let expr = lower_expr(&parsed).map_err(|reason| rule.unsupported(reason))?;
    let source = parsed.to_string();
    let message = rule
        .message
        .as_ref()
        .map(|message| quote! { .with_message(#message) });
    let code = rule.code.as_ref().map(|code| quote! { .with_code(#code) });
    Ok(quote! { ::sidex::validation::Rule::new(#source, #expr) #message #code })
}

/// Generates the expression of a rule or returns why it is unsupported.
fn lower_expr(expr: &Expr) -> std::result::Result<TokenStream, &'static str> {
    match expr {
        Expr::Compare { operands, ops } => {
            let operands = operands
                .iter()
                .map(lower_operand)
                .collect::<std::result::Result<Vec<_>, _>>()?;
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
            Ok(quote! {
                ::sidex::validation::Expr::Compare {
                    operands: &[#(#operands),*],
                    ops: &[#(#ops),*],
                }
            })
        }
        Expr::Call { name, args } if name == "matches" => {
            let [operand, Expr::Lit(expr::Literal::String(pattern))] = args.as_slice() else {
                return Err("expected `matches(<operand>, \"<pattern>\")`");
            };
            let operand = lower_operand(operand)?;
            Ok(quote! {
                ::sidex::validation::Expr::Matches { operand: #operand, pattern: #pattern }
            })
        }
        _ => Err("expected a comparison or `matches`"),
    }
}

/// Generates an operand of a rule or returns why it is unsupported.
fn lower_operand(operand: &Expr) -> std::result::Result<TokenStream, &'static str> {
    match operand {
        Expr::Underscore => Ok(quote! { ::sidex::validation::Operand::Value }),
        Expr::Member { path } => Ok(quote! { ::sidex::validation::Operand::Member(&[#(#path),*]) }),
        Expr::Lit(expr::Literal::String(value)) => {
            Ok(quote! { ::sidex::validation::Operand::String(#value) })
        }
        Expr::Lit(expr::Literal::Number(number)) => {
            if let Ok(value) = number.parse() {
                let value = Literal::i128_suffixed(value);
                Ok(quote! { ::sidex::validation::Operand::Int(#value) })
            } else if let Ok(value) = number.parse() {
                let value = Literal::f64_suffixed(value);
                Ok(quote! { ::sidex::validation::Operand::Float(#value) })
            } else {
                Err("invalid operand")
            }
        }
        Expr::Call { .. } | Expr::Compare { .. } => Err("invalid operand"),
    }
}
