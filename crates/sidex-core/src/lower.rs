//! Lowering of syntax trees to the intermediate representation.

use sidex_diagnostics::Diagnostic;
use sidex_ir as ir;
use sidex_ir::ImportTarget;
use sidex_syntax::ast;
use sidex_syntax::tokens::Delimiter;
use sidex_syntax::tokens::Literal;
use sidex_syntax::tokens::Token;
use sidex_syntax::tokens::TokenKind;

use crate::program::Program;
use crate::scope::Scope;

/// Lowers `program` without parsing its attributes.
///
/// Returns the scopes of the schemas in addition, which parsing the attributes requires.
pub(crate) fn lower(program: &Program, root: ir::BundleIdx) -> (ir::Ir, Vec<Scope<'_>>) {
    let mut ir = ir::Ir::new(root).with_sources(program.sources().to_vec());
    for bundle in program.bundles() {
        ir.insert_bundle(
            ir::Bundle::new(bundle.manifest.metadata.clone())
                .with_is_internal(bundle.is_internal)
                .with_groups(bundle.manifest.groups.clone()),
        );
    }
    let mut scopes = Vec::new();
    for (idx, schema) in program.schemas().iter().enumerate() {
        let scope = Scope::new(program, ir::SchemaIdx::from(idx));
        let schema_idx = ir.insert_schema(
            ir::Schema::new(schema.bundle, schema.name.clone())
                .with_docs(lower_docs(&schema.docs))
                .with_source(Some(schema.source))
                .with_imports(scope.names().clone()),
        );
        for &def in &schema.defs {
            let def = &program.def(def).ast;
            let types = TypeLowering {
                program,
                scope: &scope,
                vars: &def.vars,
            };
            ir.insert_def(lower_def(schema_idx, def, &types));
        }
        scopes.push(scope);
    }
    (ir, scopes)
}

fn lower_def(schema: ir::SchemaIdx, def: &ast::Def, types: &TypeLowering<'_>) -> ir::Def {
    let kind = match &def.kind {
        ast::DefKind::Alias(typ) => ir::DefKind::TypeAlias(ir::TypeAliasDef::new(types.lower(typ))),
        ast::DefKind::Opaque => ir::DefKind::OpaqueType(ir::OpaqueTypeDef::new()),
        ast::DefKind::Record(fields) => {
            let fields = fields.iter().map(|field| {
                ir::Field::new(lower_name(&field.name), types.lower(&field.typ))
                    .with_docs(lower_docs(&field.docs))
                    .with_attrs(lower_attrs(&field.attrs))
                    .with_is_optional(field.is_optional)
                    .with_span(Some(field.name.span.clone()))
            });
            ir::DefKind::RecordType(
                ir::RecordTypeDef::new().with_fields(fields.collect::<Vec<_>>()),
            )
        }
        ast::DefKind::Variant(cases) => {
            let cases = cases.iter().map(|case| {
                ir::Variant::new(lower_name(&case.name))
                    .with_docs(lower_docs(&case.docs))
                    .with_attrs(lower_attrs(&case.attrs))
                    .with_typ(case.typ.as_ref().map(|typ| types.lower(typ)))
                    .with_span(Some(case.name.span.clone()))
            });
            ir::DefKind::VariantType(
                ir::VariantTypeDef::new().with_variants(cases.collect::<Vec<_>>()),
            )
        }
        ast::DefKind::Wrapper(typ) => {
            ir::DefKind::WrapperType(ir::WrapperTypeDef::new(types.lower(typ)))
        }
    };
    let vars = def.vars.iter().map(|var| ir::TypeVar::new(lower_name(var)));
    ir::Def::new(schema, lower_name(&def.name), kind)
        .with_docs(lower_docs(&def.docs))
        .with_vars(vars.collect::<Vec<_>>())
        .with_attrs(lower_attrs(&def.attrs))
        .with_span(Some(def.name.span.clone()))
}

fn lower_name(name: &ast::Identifier) -> ir::Ident {
    ir::Ident::new(name.to_string())
}

fn lower_docs(docs: &ast::Docs) -> Option<ir::Docs> {
    (!docs.lines.is_empty()).then(|| ir::Docs::new(docs.to_string()))
}

/// Lowers the types of a definition.
struct TypeLowering<'a> {
    program: &'a Program,
    scope: &'a Scope<'a>,
    /// The type variables of the definition.
    vars: &'a [ast::Identifier],
}

impl TypeLowering<'_> {
    /// Lowers a type and reports paths that do not refer to a type.
    fn lower(&self, typ: &ast::TypeExpr) -> ir::Type {
        match typ {
            ast::TypeExpr::Instance { path, args } => {
                if let Some(var) = self.type_var(path) {
                    return ir::Type::new(ir::TypeKind::TypeVar(ir::TypeVarType::new(var)));
                }
                let Some(def) = self.resolve(path) else {
                    return self.placeholder();
                };
                instance(def, args.iter().map(|arg| self.lower(arg)).collect())
            }
            ast::TypeExpr::Sequence(element) => {
                instance(self.builtin("Sequence"), vec![self.lower(element)])
            }
            ast::TypeExpr::Map { key, value } => {
                let args = vec![self.lower(key), self.lower(value)];
                instance(self.builtin("Map"), args)
            }
            ast::TypeExpr::Missing => self.placeholder(),
        }
    }

    fn type_var(&self, path: &ast::Path) -> Option<ir::TypeVarIdx> {
        let ([name], false) = (&path.segments[..], path.is_absolute) else {
            return None;
        };
        let idx = self
            .vars
            .iter()
            .position(|var| var.as_str() == name.as_str())?;
        Some(ir::TypeVarIdx::from(idx))
    }

    fn resolve(&self, path: &ast::Path) -> Option<ir::DefRef> {
        let segments = path.segments.iter().map(|segment| segment.as_str());
        let target = self
            .scope
            .resolve(path.is_absolute, &segments.collect::<Vec<_>>());
        let kind = match target {
            Ok(ImportTarget::Def(def)) => return Some(def),
            Ok(ImportTarget::Schema(_)) => "a schema",
            Ok(ImportTarget::Bundle(_)) => "a bundle",
            Err(error) => {
                let segment = &path.segments[error.segment()];
                error.report(segment);
                return None;
            }
        };
        let last = path.segments.last().map(|segment| segment.span.clone());
        Diagnostic::error(format!("`{path}` is {kind}, not a type."))
            .with_labeled_span(last, "not a type")
            .emit();
        None
    }

    /// A type for types with an error, which has been reported.
    fn placeholder(&self) -> ir::Type {
        instance(self.builtin("json"), Vec::new())
    }

    fn builtin(&self, name: &str) -> ir::DefRef {
        let def = self.program.find_def(self.program.builtins(), name);
        def.expect("the standard library should contain all types with special syntax")
    }
}

fn instance(def: ir::DefRef, args: Vec<ir::Type>) -> ir::Type {
    ir::Type::new(ir::TypeKind::Instance(
        ir::InstanceType::new(def).with_subst(args),
    ))
}

/// Lowers attributes without the ones that have no representation, which are reported.
fn lower_attrs(attrs: &[ast::Attr]) -> Vec<ir::Attr> {
    let mut lowered = Vec::new();
    for attr in attrs {
        let kind = match &attr.kind {
            ast::AttrKind::Path(path) => Some(ir::AttrKind::Path(path.to_string())),
            ast::AttrKind::List { path, args } => {
                Some(ir::AttrKind::List(ir::AttrList {
                    path: path.to_string(),
                    args: lower_attrs(args),
                }))
            }
            ast::AttrKind::Assign { path, value } => {
                lower_attr_value(value).map(|value| {
                    ir::AttrKind::Assign(ir::AttrAssign {
                        path: path.to_string(),
                        value,
                    })
                })
            }
            ast::AttrKind::Tokens(_) => lower_attr_value(attr).map(ir::AttrKind::Value),
        };
        let lower = |kind| ir::Attr::new(kind).with_span(Some(attr.span.clone()));
        lowered.extend(kind.map(lower));
    }
    lowered
}

/// Lowers the value of an attribute, which is reported if it is not supported.
fn lower_attr_value(value: &ast::Attr) -> Option<ir::AttrValue> {
    let lowered = match &value.kind {
        ast::AttrKind::Path(path) => Some(ir::AttrValue::Path(path.to_string())),
        ast::AttrKind::Tokens(tokens) => lower_tokens(tokens),
        ast::AttrKind::List { .. } | ast::AttrKind::Assign { .. } => None,
    };
    if lowered.is_none() {
        Diagnostic::warning("Attributes do not support this value.")
            .with_labeled_span(Some(value.span.clone()), "this value is ignored")
            .with_help("Use a literal, a path, or tokens between braces.")
            .emit();
    }
    lowered
}

fn lower_tokens(tokens: &[Token]) -> Option<ir::AttrValue> {
    match tokens {
        [token] => {
            let TokenKind::Literal(literal) = &token.kind else {
                return None;
            };
            Some(match literal {
                Literal::Number(number) => ir::AttrValue::Number(number.to_string()),
                Literal::String(string) => ir::AttrValue::String(string.to_string()),
                Literal::Boolean(value) => ir::AttrValue::Bool(*value),
            })
        }
        [open, tokens @ .., _] if open.kind == TokenKind::Open(Delimiter::Brace) => {
            let mut value = ir::TokensValue::new(tokens_to_string(tokens));
            if let [first, .., last] | [first @ last] = tokens {
                let (start, end) = (first.span.start, last.span.end);
                value.span = Some(ir::Span::new(first.span.src, start, end));
            }
            Some(ir::AttrValue::Tokens(value))
        }
        _ => None,
    }
}

/// Formats tokens such that parsing the result yields the same tokens.
fn tokens_to_string(tokens: &[Token]) -> String {
    let mut text = String::new();
    for token in tokens {
        text.push_str(&token.kind.to_string());
        if !token.is_joined {
            text.push(' ');
        }
    }
    text.truncate(text.trim_end().len());
    text
}
